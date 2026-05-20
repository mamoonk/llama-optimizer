use crate::analyzer::gguf::ModelInfo;
use crate::benchmark::config::BenchmarkMode;
use crate::benchmark::runner::RunResult;
use crate::optimizer::candidate::OptimizationResult;
use crate::types::HardwareInfo;

#[tauri::command]
pub fn run_optimization(
    mode: BenchmarkMode,
    hardware: HardwareInfo,
    model: ModelInfo,
    results: Vec<RunResult>,
) -> OptimizationResult {
    crate::optimizer::optimize::run_optimization(mode, hardware, model, results)
}
