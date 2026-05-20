use crate::analyzer::{estimate, gguf};
use crate::types::InferenceConfig;

#[tauri::command]
pub fn analyze_model(path: String) -> Result<gguf::ModelInfo, String> {
    gguf::analyze_gguf(&path)
}

#[tauri::command]
pub fn estimate_resources(
    model: gguf::ModelInfo,
    config: InferenceConfig,
) -> estimate::ResourceEstimate {
    estimate::estimate_resources(&model, &config)
}

#[tauri::command]
pub fn find_max_context(
    model: gguf::ModelInfo,
    vram_gb: f64,
    ram_gb: f64,
) -> u64 {
    estimate::find_max_context_for_hardware(&model, vram_gb, ram_gb)
}
