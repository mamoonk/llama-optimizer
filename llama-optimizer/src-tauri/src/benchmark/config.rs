use serde::{Deserialize, Serialize};

use crate::types::HardwareInfo;
use crate::analyzer::gguf::ModelInfo;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BenchmarkMode {
    Turbo,
    Balanced,
    LowVRAM,
    LongContext,
    Server,
}

impl BenchmarkMode {
    #[allow(dead_code)]
    pub fn label(&self) -> &str {
        match self {
            BenchmarkMode::Turbo => "Turbo - Max TPS",
            BenchmarkMode::Balanced => "Balanced - Quality/Speed",
            BenchmarkMode::LowVRAM => "Low VRAM - Fit weak GPUs",
            BenchmarkMode::LongContext => "Long Context - Max context",
            BenchmarkMode::Server => "Server - Multi-user",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkConfig {
    pub threads: Vec<u32>,
    pub threads_batch: Option<u32>,
    pub gpu_layers: Vec<u32>,
    pub batch_size: Vec<u32>,
    pub ubatch_size: Option<u32>,
    pub flash_attn: Vec<bool>,
    pub cache_type_k: Vec<String>,
    pub cache_type_v: Vec<String>,
    pub ctx_size: u32,
    pub numa: bool,
    pub cont_batching: bool,
    pub mode: BenchmarkMode,
}

impl BenchmarkConfig {
    pub fn for_mode(mode: BenchmarkMode, hw: &HardwareInfo, model: Option<&ModelInfo>) -> Self {
        let logical_cores = hw.cpu.logical_cores;
        let has_gpu = hw.gpus.iter().any(|g| g.vram_bytes > 0);
        let max_gpu_layers = model.map(|m| m.block_count as u32).unwrap_or(99);
        let has_nvidia = hw.gpus.iter().any(|g| g.vendor == "NVIDIA");

        match mode {
            BenchmarkMode::Turbo => Self {
                threads: vec![logical_cores, (logical_cores / 2).max(4)],
                threads_batch: None,
                gpu_layers: if has_gpu { vec![max_gpu_layers, max_gpu_layers / 2] } else { vec![0] },
                batch_size: vec![2048, 4096],
                ubatch_size: Some(512),
                flash_attn: if has_nvidia { vec![true] } else { vec![false] },
                cache_type_k: vec!["f16".to_string()],
                cache_type_v: vec!["f16".to_string()],
                ctx_size: 8192,
                numa: false,
                cont_batching: false,
                mode,
            },
            BenchmarkMode::Balanced => Self {
                threads: vec![(logical_cores / 2).max(4), logical_cores / 4],
                threads_batch: None,
                gpu_layers: if has_gpu { vec![max_gpu_layers, max_gpu_layers / 2] } else { vec![0] },
                batch_size: vec![2048],
                ubatch_size: Some(512),
                flash_attn: if has_nvidia { vec![true, false] } else { vec![false] },
                cache_type_k: vec!["f16".to_string(), "q8_0".to_string()],
                cache_type_v: vec!["f16".to_string(), "q8_0".to_string()],
                ctx_size: 16384,
                numa: false,
                cont_batching: false,
                mode,
            },
            BenchmarkMode::LowVRAM => Self {
                threads: vec![(logical_cores / 2).max(4)],
                threads_batch: None,
                gpu_layers: if has_gpu { vec![max_gpu_layers.min(20), max_gpu_layers.min(10)] } else { vec![0] },
                batch_size: vec![512, 1024],
                ubatch_size: Some(256),
                flash_attn: vec![false],
                cache_type_k: vec!["q8_0".to_string(), "q4_0".to_string()],
                cache_type_v: vec!["q8_0".to_string(), "q4_0".to_string()],
                ctx_size: 4096,
                numa: false,
                cont_batching: false,
                mode,
            },
            BenchmarkMode::LongContext => Self {
                threads: vec![(logical_cores / 2).max(4)],
                threads_batch: None,
                gpu_layers: if has_gpu { vec![max_gpu_layers] } else { vec![0] },
                batch_size: vec![1024, 2048],
                ubatch_size: Some(512),
                flash_attn: if has_nvidia { vec![true] } else { vec![false] },
                cache_type_k: vec!["q8_0".to_string()],
                cache_type_v: vec!["q8_0".to_string()],
                ctx_size: 32768,
                numa: true,
                cont_batching: false,
                mode,
            },
            BenchmarkMode::Server => Self {
                threads: vec![logical_cores],
                threads_batch: Some((logical_cores / 2).max(4)),
                gpu_layers: if has_gpu { vec![max_gpu_layers] } else { vec![0] },
                batch_size: vec![4096, 2048],
                ubatch_size: Some(1024),
                flash_attn: if has_nvidia { vec![true] } else { vec![false] },
                cache_type_k: vec!["f16".to_string(), "q8_0".to_string()],
                cache_type_v: vec!["f16".to_string(), "q8_0".to_string()],
                ctx_size: 32768,
                numa: true,
                cont_batching: true,
                mode,
            },
        }
    }

    pub fn combinations(&self) -> Vec<SingleBenchConfig> {
        let mut combos = Vec::new();
        for &threads in &self.threads {
            for &gpu_layers in &self.gpu_layers {
                for &batch_size in &self.batch_size {
                    for &flash_attn in &self.flash_attn {
                        for cache_k in &self.cache_type_k {
                            for cache_v in &self.cache_type_v {
                                combos.push(SingleBenchConfig {
                                    threads,
                                    threads_batch: self.threads_batch,
                                    gpu_layers,
                                    batch_size,
                                    ubatch_size: self.ubatch_size.unwrap_or(batch_size / 4),
                                    flash_attn,
                                    cache_type_k: cache_k.clone(),
                                    cache_type_v: cache_v.clone(),
                                    ctx_size: self.ctx_size,
                                    numa: self.numa,
                                    cont_batching: self.cont_batching,
                                });
                            }
                        }
                    }
                }
            }
        }
        combos
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SingleBenchConfig {
    pub threads: u32,
    pub threads_batch: Option<u32>,
    pub gpu_layers: u32,
    pub batch_size: u32,
    pub ubatch_size: u32,
    pub flash_attn: bool,
    pub cache_type_k: String,
    pub cache_type_v: String,
    pub ctx_size: u32,
    pub numa: bool,
    pub cont_batching: bool,
}

impl SingleBenchConfig {
    pub fn to_llama_bench_args(&self, model_path: &str) -> Vec<String> {
        let mut args = vec![
            "-m".to_string(), model_path.to_string(),
            "-t".to_string(), self.threads.to_string(),
            "-ngl".to_string(), self.gpu_layers.to_string(),
            "-b".to_string(), self.batch_size.to_string(),
            "-ub".to_string(), self.ubatch_size.to_string(),
            "-p".to_string(), "512".to_string(),
            "-n".to_string(), "128".to_string(),
            "-r".to_string(), "2".to_string(),
            "-o".to_string(), "json".to_string(),
        ];

        if self.flash_attn {
            args.push("-fa".to_string());
            args.push("1".to_string());
        }

        if self.cont_batching {
            args.push("-b".to_string());
            args.push(self.batch_size.to_string());
        }

        if self.numa {
            args.push("--numa".to_string());
        }

        args
    }

    pub fn label(&self) -> String {
        format!(
            "t{}_g{}_b{}_fa{}_{}_{}",
            self.threads, self.gpu_layers, self.batch_size,
            if self.flash_attn { 1 } else { 0 },
            self.cache_type_k, self.cache_type_v,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_hw() -> HardwareInfo {
        use crate::types::*;
        HardwareInfo {
            cpu: CpuInfo {
                vendor: "GenuineIntel".into(), brand: "i9-13900K".into(), model_name: "i9-13900K".into(),
                physical_cores: 16, logical_cores: 24, l1_cache: "1.5 MB".into(), l2_cache: "32 MB".into(),
                l3_cache: "36 MB".into(), features: vec!["AVX2".into()], architecture: "x86-64".into(),
                base_frequency_mhz: Some(3000),
            },
            gpus: vec![GpuInfo {
                vendor: "NVIDIA".into(), model: "RTX 4090".into(), vram_bytes: 24_000_000_000,
                driver_version: "545.0".into(), compute_capability: Some("8.9".into()), backend: "CUDA".into(),
            }],
            memory: MemoryInfo {
                total_bytes: 64_000_000_000, available_bytes: 48_000_000_000, used_bytes: 16_000_000_000,
                total_gb: 64.0, available_gb: 48.0, bandwidth_gbs: Some(80.0),
            },
            storage: vec![],
            runtime: RuntimeInfo {
                os: OsInfo { name: "Windows".into(), version: "10".into(), kernel: "10.0".into(), arch: "x86-64".into() },
                cuda: Some(CudaInfo { version: "12.1".into(), device_count: 1 }),
                rocm: None, vulkan: true, metal: false,
            },
            machine_uid: "test".into(),
        }
    }

    #[test]
    fn test_turbo_mode_generates_configs() {
        let hw = mock_hw();
        let config = BenchmarkConfig::for_mode(BenchmarkMode::Turbo, &hw, None);
        let combos = config.combinations();
        assert!(!combos.is_empty());
        assert!(combos.iter().any(|c| c.gpu_layers > 0));
    }

    #[test]
    fn test_low_vram_limits_gpu_layers() {
        let hw = mock_hw();
        let config = BenchmarkConfig::for_mode(BenchmarkMode::LowVRAM, &hw, None);
        let combos = config.combinations();
        for c in &combos {
            assert!(c.gpu_layers <= 20);
        }
    }

    #[test]
    fn test_long_context_uses_quantized_cache() {
        let hw = mock_hw();
        let config = BenchmarkConfig::for_mode(BenchmarkMode::LongContext, &hw, None);
        let combos = config.combinations();
        assert!(combos.iter().any(|c| c.cache_type_k == "q8_0"));
    }

    #[test]
    fn test_server_has_cont_batching() {
        let hw = mock_hw();
        let config = BenchmarkConfig::for_mode(BenchmarkMode::Server, &hw, None);
        let combos = config.combinations();
        assert!(combos.iter().all(|c| c.cont_batching));
    }

    #[test]
    fn test_combinations_are_unique() {
        let hw = mock_hw();
        let config = BenchmarkConfig::for_mode(BenchmarkMode::Balanced, &hw, None);
        let combos = config.combinations();
        let labels: std::collections::HashSet<String> = combos.iter().map(|c| c.label()).collect();
        assert_eq!(combos.len(), labels.len());
    }

    #[test]
    fn test_args_include_model_path() {
        let config = SingleBenchConfig {
            threads: 8, threads_batch: None, gpu_layers: 99, batch_size: 2048,
            ubatch_size: 512, flash_attn: true, cache_type_k: "f16".into(),
            cache_type_v: "f16".into(), ctx_size: 8192, numa: false, cont_batching: false,
        };
        let args = config.to_llama_bench_args("model.gguf");
        assert!(args.contains(&"-m".to_string()));
        assert!(args.contains(&"model.gguf".to_string()));
    }
}
