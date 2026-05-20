use serde::{Deserialize, Serialize};
use crate::benchmark::config::SingleBenchConfig;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoredConfig {
    pub config: SingleBenchConfig,
    pub tg_avg: f64,
    pub pp_avg: f64,
    pub memory_gb: f64,
    pub score: f64,
    pub is_measured: bool,
}

impl ScoredConfig {
    #[allow(dead_code)]
    pub fn label(&self) -> String {
        self.config.label()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationResult {
    pub best: ScoredConfig,
    pub ranked: Vec<ScoredConfig>,
    pub total_measured: usize,
    pub total_candidates: usize,
    pub mode_label: String,
}
