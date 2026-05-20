use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkOutput {
    pub pp_avg: f64,
    pub pp_std: f64,
    pub tg_avg: f64,
    pub tg_std: f64,
    pub n_prompt: u32,
    pub n_gen: u32,
    pub model_filename: String,
    pub model_size: String,
    pub model_param_count: String,
    pub backend: String,
    pub n_gpu_layers: u32,
    pub main_gpu: String,
    pub cuda_cores: Option<String>,
    pub threads: u32,
    pub flash_attn: bool,
    pub batch_size: u32,
    pub ubatch_size: u32,
    pub ctx_size: u32,
    pub cache_type_k: String,
    pub cache_type_v: String,
    pub timestamp: String,
}

#[derive(Debug, Deserialize)]
struct LlamaBenchEntry {
    #[serde(rename = "n_prompt")]
    n_prompt: Option<u32>,
    #[serde(rename = "n_gen")]
    n_gen: Option<u32>,
    #[serde(rename = "avg_pp")]
    avg_pp: Option<f64>,
    #[serde(rename = "stddev_pp")]
    stddev_pp: Option<f64>,
    #[serde(rename = "avg_tg")]
    avg_tg: Option<f64>,
    #[serde(rename = "stddev_tg")]
    stddev_tg: Option<f64>,
    #[serde(rename = "model_filename")]
    model_filename: Option<String>,
    #[serde(rename = "model_size")]
    model_size: Option<String>,
    #[serde(rename = "model_param_count")]
    model_param_count: Option<String>,
    #[serde(rename = "backend")]
    backend: Option<String>,
    #[serde(rename = "n_gpu_layers")]
    n_gpu_layers: Option<u32>,
    #[serde(rename = "main_gpu")]
    main_gpu: Option<String>,
    #[serde(rename = "cuda_cores")]
    cuda_cores: Option<String>,
    #[serde(rename = "threads")]
    threads: Option<u32>,
    #[serde(rename = "flash_attn")]
    flash_attn: Option<bool>,
    #[serde(rename = "batch_size")]
    batch_size: Option<u32>,
    #[serde(rename = "ubatch_size")]
    ubatch_size: Option<u32>,
    #[serde(rename = "n_ctx")]
    n_ctx: Option<u32>,
    #[serde(rename = "cache_type_k")]
    cache_type_k: Option<String>,
    #[serde(rename = "cache_type_v")]
    cache_type_v: Option<String>,
    #[serde(rename = "timestamp")]
    timestamp: Option<String>,
}

pub fn parse_benchmark_output(stdout: &str) -> Result<BenchmarkOutput, String> {
    let trimmed = stdout.trim();
    if trimmed.is_empty() {
        return Err("Empty output from llama-bench".to_string());
    }

    let entries: Vec<LlamaBenchEntry> = serde_json::from_str(trimmed)
        .map_err(|e| format!("JSON parse error: {}", e))?;

    let entry = entries.into_iter().next()
        .ok_or_else(|| "No benchmark entries found in output".to_string())?;

    Ok(BenchmarkOutput {
        pp_avg: entry.avg_pp.unwrap_or(0.0),
        pp_std: entry.stddev_pp.unwrap_or(0.0),
        tg_avg: entry.avg_tg.unwrap_or(0.0),
        tg_std: entry.stddev_tg.unwrap_or(0.0),
        n_prompt: entry.n_prompt.unwrap_or(512),
        n_gen: entry.n_gen.unwrap_or(128),
        model_filename: entry.model_filename.unwrap_or_default(),
        model_size: entry.model_size.unwrap_or_default(),
        model_param_count: entry.model_param_count.unwrap_or_default(),
        backend: entry.backend.unwrap_or_else(|| "unknown".to_string()),
        n_gpu_layers: entry.n_gpu_layers.unwrap_or(0),
        main_gpu: entry.main_gpu.unwrap_or_default(),
        cuda_cores: entry.cuda_cores,
        threads: entry.threads.unwrap_or(0),
        flash_attn: entry.flash_attn.unwrap_or(false),
        batch_size: entry.batch_size.unwrap_or(0),
        ubatch_size: entry.ubatch_size.unwrap_or(0),
        ctx_size: entry.n_ctx.unwrap_or(0),
        cache_type_k: entry.cache_type_k.unwrap_or_else(|| "f16".to_string()),
        cache_type_v: entry.cache_type_v.unwrap_or_else(|| "f16".to_string()),
        timestamp: entry.timestamp.unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_empty_output() {
        let result = parse_benchmark_output("");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_invalid_json() {
        let result = parse_benchmark_output("not json at all");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_valid_entry() {
        let json = r#"[{
            "n_prompt": 512,
            "n_gen": 128,
            "avg_pp": 5200.5,
            "stddev_pp": 50.0,
            "avg_tg": 182.3,
            "stddev_tg": 2.5,
            "model_filename": "mistral.gguf",
            "model_size": "4.2 GiB",
            "model_param_count": "7.0 B",
            "backend": "CUDA",
            "n_gpu_layers": 99,
            "main_gpu": "Tesla T4",
            "threads": 16,
            "flash_attn": true,
            "batch_size": 2048,
            "ubatch_size": 512,
            "n_ctx": 8192,
            "cache_type_k": "f16",
            "cache_type_v": "f16",
            "timestamp": "2026-01-01T00:00:00Z"
        }]"#;
        let result = parse_benchmark_output(json);
        assert!(result.is_ok());
        let out = result.unwrap();
        assert!((out.pp_avg - 5200.5).abs() < 0.01);
        assert!((out.tg_avg - 182.3).abs() < 0.01);
        assert_eq!(out.backend, "CUDA");
        assert!(out.flash_attn);
        assert_eq!(out.n_gpu_layers, 99);
    }

    #[test]
    fn test_parse_minimal_entry() {
        let json = r#"[{
            "avg_pp": 100.0,
            "avg_tg": 50.0,
            "model_filename": "test.gguf"
        }]"#;
        let result = parse_benchmark_output(json);
        assert!(result.is_ok());
        let out = result.unwrap();
        assert!((out.pp_avg - 100.0).abs() < 0.01);
        assert_eq!(out.model_filename, "test.gguf");
        assert_eq!(out.backend, "unknown");
    }
}
