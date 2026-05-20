use crate::analyzer::gguf::ModelInfo;
use crate::benchmark::config::{BenchmarkConfig, BenchmarkMode, SingleBenchConfig};
use crate::benchmark::runner::RunResult;
use crate::optimizer::candidate::ScoredConfig;
use crate::types::HardwareInfo;

fn estimate_memory_gb(config: &SingleBenchConfig, model: &ModelInfo) -> f64 {
    let model_size = model.file_size_bytes as f64 / 1_000_000_000.0;
    let kv_per_token = 2.0 * (config.cache_type_k.as_bytes().len() as f64
        + config.cache_type_v.as_bytes().len() as f64)
        * config.ctx_size as f64 * model.head_count_kv as f64
        / 1_000_000_000.0;
    let offload_ratio = config.gpu_layers as f64 / model.block_count.max(1) as f64;
    (model_size * offload_ratio + kv_per_token * 0.5).max(0.1)
}

fn compute_score(tg_avg: f64, pp_avg: f64, memory_gb: f64, hw: &HardwareInfo, mode: &BenchmarkMode) -> f64 {
    let norm_tg = (tg_avg / 200.0).min(1.0);
    let norm_pp = (pp_avg / 5000.0).min(1.0);
    let total_ram = hw.memory.total_gb.max(1.0);
    let mem_penalty = if memory_gb > total_ram { 0.3 } else { 1.0 };

    let (w_tg, w_pp, _w_mem) = match mode {
        BenchmarkMode::Turbo => (0.6, 0.3, 0.1),
        BenchmarkMode::Balanced => (0.35, 0.35, 0.3),
        BenchmarkMode::LowVRAM => (0.2, 0.2, 0.6),
        BenchmarkMode::LongContext => (0.3, 0.4, 0.3),
        BenchmarkMode::Server => (0.4, 0.2, 0.4),
    };

    (w_tg * norm_tg + w_pp * norm_pp) * mem_penalty
}

pub fn score_all_configs(
    mode: BenchmarkMode,
    hw: &HardwareInfo,
    model: &ModelInfo,
    results: Vec<RunResult>,
) -> Vec<ScoredConfig> {
    let bench_cfg = BenchmarkConfig::for_mode(mode.clone(), hw, Some(model));
    let all_candidates = bench_cfg.combinations();
    let mut measured: Vec<ScoredConfig> = Vec::new();
    let mut unmeasured: Vec<SingleBenchConfig> = Vec::new();

    for candidate in all_candidates {
        let label = candidate.label();
        if let Some(r) = results.iter().find(|r| r.config_label == label && r.success) {
            if let Some(ref out) = r.output {
                let mem_gb = estimate_memory_gb(&candidate, model);
                let score = compute_score(out.tg_avg, out.pp_avg, mem_gb, hw, &mode);
                measured.push(ScoredConfig {
                    config: candidate,
                    tg_avg: out.tg_avg,
                    pp_avg: out.pp_avg,
                    memory_gb: mem_gb,
                    score,
                    is_measured: true,
                });
            }
        } else {
            unmeasured.push(candidate);
        }
    }

    let mut gp = super::surrogate::GaussianProcess::new(1.0, 1.0, 0.1);

    let max_threads = hw.cpu.logical_cores;
    let max_layers = model.block_count as u32;
    let max_batch = 4096u32;

    for sc in &measured {
        let x = super::surrogate::encode_config(&sc.config, max_threads, max_layers, max_batch);
        gp.add_observation(x, sc.score);
    }

    let l = gp.fit();

    let predicted: Vec<ScoredConfig> = unmeasured
        .into_iter()
        .map(|candidate| {
            let mem_gb = estimate_memory_gb(&candidate, model);
            let (pred_score, _var) = if let Some(ref chol) = l {
                let x = super::surrogate::encode_config(&candidate, max_threads, max_layers, max_batch);
                gp.predict(chol, &x)
            } else {
                (0.05, 0.0)
            };
            ScoredConfig { config: candidate, tg_avg: 0.0, pp_avg: 0.0, memory_gb: mem_gb, score: pred_score, is_measured: false }
        })
        .collect();

    let mut all: Vec<ScoredConfig> = measured;
    all.extend(predicted);
    all.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    all
}
