use std::time::Duration;
use tauri::{AppHandle, Emitter};

use crate::benchmark::{self, config::*, downloader::DownloadProgress, runner::RunResult, synthetic::SyntheticResults};
use crate::types::HardwareInfo;
use crate::analyzer::gguf::ModelInfo;

#[tauri::command]
pub fn get_benchmark_configs(
    mode: BenchmarkMode,
    hardware: HardwareInfo,
    model: Option<ModelInfo>,
) -> Vec<SingleBenchConfig> {
    let config = BenchmarkConfig::for_mode(mode, &hardware, model.as_ref());
    config.combinations()
}

#[tauri::command]
pub fn run_benchmark(
    app: AppHandle,
    bench_path: String,
    config: SingleBenchConfig,
    model_path: String,
) -> RunResult {
    let path = std::path::Path::new(&bench_path);
    let result = benchmark::runner::run_single_benchmark(
        path,
        &config,
        &model_path,
        Duration::from_secs(120),
    );

    let _ = app.emit("benchmark-done", &result);

    result
}

#[tauri::command]
pub async fn download_llama_cpp(
    app: AppHandle,
    install_dir: String,
    backend: String,
) -> Result<String, String> {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<DownloadProgress>();

    let install_path = std::path::Path::new(&install_dir).to_path_buf();

    let app_clone = app.clone();
    tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            let _ = app_clone.emit("download-progress", &progress);
        }
    });

    let result = benchmark::downloader::download_llama_cpp(&install_path, &backend, tx).await?;

    Ok(result.to_string_lossy().to_string())
}

#[tauri::command]
pub fn check_llama_bench(install_dir: String) -> Option<String> {
    let path = std::path::Path::new(&install_dir);
    benchmark::runner::find_llama_bench(path)
        .map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
pub fn run_synthetic_benchmarks() -> SyntheticResults {
    benchmark::synthetic::run_synthetic_benchmarks()
}

#[tauri::command]
pub fn check_latest_release() -> Result<String, String> {
    let rt = tokio::runtime::Runtime::new()
        .map_err(|e| format!("Failed to create runtime: {}", e))?;
    rt.block_on(benchmark::downloader::check_latest_release())
}
