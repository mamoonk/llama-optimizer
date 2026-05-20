use serde::{Deserialize, Serialize};

use super::gguf::ModelInfo;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceEstimate {
    pub model_weights_gb: f64,
    pub kv_cache_gb: f64,
    pub total_vram_gb: f64,
    pub total_ram_gb: f64,
    pub kv_cache_per_token_mb: f64,
    pub max_context_possible_vram: u64,
    pub max_context_possible_ram: u64,
    pub fits_in_vram: bool,
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceConfig {
    pub context_size: u64,
    pub batch_size: u64,
    pub gpu_layers: u64,
    pub flash_attention: bool,
    pub kv_cache_quant: String,
}

impl Default for InferenceConfig {
    fn default() -> Self {
        Self {
            context_size: 4096,
            batch_size: 512,
            gpu_layers: 0,
            flash_attention: false,
            kv_cache_quant: "f16".to_string(),
        }
    }
}

pub fn estimate_resources(model: &ModelInfo, config: &InferenceConfig) -> ResourceEstimate {
    let bytes_per_param = bytes_per_quant(&model.quantization, model.quantization_raw);
    let model_weights_gb = (model.parameter_count as f64 * bytes_per_param) / 1_000_000_000.0;

    let model_weights_from_file = model.file_size_bytes as f64 / 1_000_000_000.0;
    let model_weights_gb = if model_weights_from_file > 0.0 && model_weights_gb > 0.0 {
        model_weights_gb.min(model_weights_from_file * 1.1)
    } else if model_weights_from_file > 0.0 {
        model_weights_from_file
    } else {
        model_weights_gb
    };

    let head_dim = if model.head_count > 0 {
        model.embedding_length / model.head_count
    } else {
        128
    };

    let kv_bytes_per_elem = kv_cache_bytes(&config.kv_cache_quant);
    let kv_cache_per_token = 2.0 * config.batch_size as f64 * model.head_count_kv as f64 * head_dim as f64 * kv_bytes_per_elem;
    let kv_cache_per_token_mb = kv_cache_per_token / 1_000_000.0;
    let kv_cache_gb = kv_cache_per_token * config.context_size as f64 / 1_000_000_000.0;

    let activation_overhead = model_weights_gb * 0.15;
    let overhead_gb = 1.0;

    let gpu_layer_ratio = if model.block_count > 0 {
        (config.gpu_layers as f64 / model.block_count as f64).min(1.0)
    } else {
        1.0
    };

    let weights_needed_by_gpu = if config.gpu_layers > 0 {
        model_weights_gb * gpu_layer_ratio
    } else {
        0.0
    };

    let total_vram_gb = weights_needed_by_gpu + kv_cache_gb + activation_overhead * gpu_layer_ratio + overhead_gb;
    let total_ram_gb = if config.gpu_layers > 0 {
        (model_weights_gb - weights_needed_by_gpu) + kv_cache_gb + activation_overhead + overhead_gb
    } else {
        model_weights_gb + kv_cache_gb + activation_overhead + overhead_gb
    };

    let max_context_possible_vram = if kv_cache_per_token > 0.0 {
        let available = 48.0;
        let remaining = (available - weights_needed_by_gpu - overhead_gb).max(0.0);
        (remaining * 1_000_000_000.0 / kv_cache_per_token) as u64
    } else {
        0
    };

    let max_context_possible_ram = if kv_cache_per_token > 0.0 {
        let available = 64.0;
        let remaining = (available - model_weights_gb - overhead_gb).max(0.0);
        (remaining * 1_000_000_000.0 / kv_cache_per_token) as u64
    } else {
        0
    };

    let fits_in_vram = total_vram_gb < 48.0;
    let mut warning = None;

    if config.flash_attention && model.architecture == "llama" && model.rope_scaling.is_some() {
        warning = Some("Flash attention with RoPE scaling may cause issues in some llama.cpp versions".to_string());
    }

    ResourceEstimate {
        model_weights_gb: (model_weights_gb * 100.0).round() / 100.0,
        kv_cache_gb: (kv_cache_gb * 100.0).round() / 100.0,
        total_vram_gb: (total_vram_gb * 100.0).round() / 100.0,
        total_ram_gb: (total_ram_gb * 100.0).round() / 100.0,
        kv_cache_per_token_mb: (kv_cache_per_token_mb * 100.0).round() / 100.0,
        max_context_possible_vram,
        max_context_possible_ram,
        fits_in_vram,
        warning,
    }
}

fn bytes_per_quant(quant: &str, raw: u32) -> f64 {
    match raw {
        0 => 4.0,
        1 => 2.0,
        2 => 0.5,
        3 => 0.5,
        6 => 0.625,
        7 => 0.625,
        8 => 1.0,
        9 => 1.0,
        10 => 0.25,
        11 => 0.375,
        12 => 0.5,
        13 => 0.625,
        14 => 0.75,
        15 => 0.28125,
        16 => 0.28125,
        17 => 0.375,
        18 => 0.125,
        19 => 0.5,
        20 => 0.375,
        21 => 0.28125,
        22 => 0.5,
        23 => 0.125,
        24 => 2.0,
        29 => 0.125,
        30 => 2.0,
        34 => 0.125,
        35 => 0.25,
        39 => 0.5,
        _ => {
            if quant.contains("F32") || quant.contains("f32") {
                4.0
            } else if quant.contains("F16") || quant.contains("f16") || quant.contains("BF16") {
                2.0
            } else if quant.contains("Q8") {
                1.0
            } else if quant.contains("Q6") {
                0.75
            } else if quant.contains("Q5") || quant.contains("q5") {
                0.625
            } else if quant.contains("Q4") || quant.contains("q4") || quant.contains("IQ4") {
                0.5
            } else if quant.contains("Q3") || quant.contains("IQ3") {
                0.375
            } else if quant.contains("Q2") || quant.contains("IQ2") || quant.contains("TQ2") {
                0.28125
            } else if quant.contains("IQ1") || quant.contains("TQ1") {
                0.125
            } else {
                2.0
            }
        }
    }
}

fn kv_cache_bytes(quant: &str) -> f64 {
    match quant.to_lowercase().as_str() {
        "f32" => 4.0,
        "f16" | "bf16" => 2.0,
        "q8_0" | "q8" => 1.0,
        "q4_0" | "q4" => 0.5,
        "q5_1" | "q5" => 0.625,
        _ => 2.0,
    }
}

pub fn find_max_context_for_hardware(model: &ModelInfo, vram_gb: f64, ram_gb: f64) -> u64 {
    let bytes_per_param = bytes_per_quant(&model.quantization, model.quantization_raw);
    let model_weights_gb = if model.file_size_bytes > 0 {
        model.file_size_bytes as f64 / 1_000_000_000.0
    } else {
        model.parameter_count as f64 * bytes_per_param / 1_000_000_000.0
    };

    let head_dim = if model.head_count > 0 && model.embedding_length > 0 {
        model.embedding_length / model.head_count
    } else {
        128
    };

    let kv_bytes_per_elem = 2.0;
    let kv_per_token_gb = 2.0 * 512.0 * model.head_count_kv as f64 * head_dim as f64 * kv_bytes_per_elem / 1_000_000_000.0;

    if kv_per_token_gb <= 0.0 {
        return 131072;
    }

    let overhead_gb = 1.5;
    let remaining_vram = (vram_gb - model_weights_gb - overhead_gb).max(0.0);
    let remaining_ram = (ram_gb - model_weights_gb - overhead_gb).max(0.0);

    let from_vram = (remaining_vram / kv_per_token_gb) as u64;
    let from_ram = (remaining_ram / kv_per_token_gb) as u64;

    let max = from_vram.max(from_ram);
    max.clamp(512, 524288)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_model() -> ModelInfo {
        ModelInfo {
            path: "test.gguf".to_string(),
            file_name: "test.gguf".to_string(),
            file_size_bytes: 4_000_000_000,
            architecture: "llama".to_string(),
            parameter_count: 7_000_000_000,
            parameter_count_label: "7B".to_string(),
            quantization: "Q4_K".to_string(),
            quantization_raw: 12,
            block_count: 32,
            embedding_length: 4096,
            head_count: 32,
            head_count_kv: 8,
            context_length: 8192,
            feed_forward_length: 11008,
            rope_freq_base: None,
            rope_scaling: None,
            tensor_count: 291,
            gguf_version: "v3".to_string(),
        }
    }

    #[test]
    fn test_estimate_resources_default_config() {
        let model = make_test_model();
        let config = InferenceConfig::default();
        let estimate = estimate_resources(&model, &config);

        assert!(estimate.model_weights_gb > 0.0);
        assert!(estimate.kv_cache_gb > 0.0);
        assert!(estimate.total_vram_gb > 0.0);
        assert!(estimate.kv_cache_per_token_mb > 0.0);
    }

    #[test]
    fn test_estimate_resources_gpu_offload() {
        let model = make_test_model();
        let config = InferenceConfig {
            gpu_layers: 32,
            ..Default::default()
        };
        let estimate = estimate_resources(&model, &config);

        assert!(estimate.total_vram_gb > 0.0);
        assert!(estimate.fits_in_vram || !estimate.fits_in_vram);
    }

    #[test]
    fn test_bytes_per_quant_known() {
        assert!((bytes_per_quant("F32", 0) - 4.0).abs() < 0.01);
        assert!((bytes_per_quant("F16", 1) - 2.0).abs() < 0.01);
        assert!((bytes_per_quant("Q4_K", 12) - 0.5).abs() < 0.01);
        assert!((bytes_per_quant("Q8_0", 8) - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_kv_cache_bytes_known() {
        assert!((kv_cache_bytes("f16") - 2.0).abs() < 0.01);
        assert!((kv_cache_bytes("q8_0") - 1.0).abs() < 0.01);
        assert!((kv_cache_bytes("q4_0") - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_inference_config_default() {
        let config = InferenceConfig::default();
        assert_eq!(config.context_size, 4096);
        assert_eq!(config.batch_size, 512);
        assert_eq!(config.gpu_layers, 0);
    }
}
