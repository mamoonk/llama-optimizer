use crate::analyzer::gguf::ModelInfo;
use crate::benchmark::config::BenchmarkMode;
use crate::benchmark::runner::RunResult;
use crate::optimizer::candidate::{OptimizationResult, ScoredConfig};
use crate::optimizer::search::score_all_configs;
use crate::types::HardwareInfo;

pub fn run_optimization(
    mode: BenchmarkMode,
    hardware: HardwareInfo,
    model: ModelInfo,
    results: Vec<RunResult>,
) -> OptimizationResult {
    let ranked = score_all_configs(mode.clone(), &hardware, &model, results);
    let mode_label = mode.label().to_string();
    let total_measured = ranked.iter().filter(|c| c.is_measured).count();
    let total_candidates = ranked.len();
    let best = ranked.first().cloned().unwrap_or_else(|| ScoredConfig {
        config: crate::benchmark::config::SingleBenchConfig {
            threads: hardware.cpu.logical_cores,
            threads_batch: None,
            gpu_layers: 0,
            batch_size: 2048,
            ubatch_size: 512,
            flash_attn: false,
            cache_type_k: "f16".to_string(),
            cache_type_v: "f16".to_string(),
            ctx_size: 8192,
            numa: false,
            cont_batching: false,
        },
        tg_avg: 0.0,
        pp_avg: 0.0,
        memory_gb: 0.0,
        score: 0.0,
        is_measured: false,
    });

    OptimizationResult { best, ranked, total_measured, total_candidates, mode_label }
}
