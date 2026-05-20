use tauri::{AppHandle, Emitter};

use crate::model_hub::huggingface::{self, HfDownloadProgress, HfModelFile, HfModelSummary};

#[tauri::command]
pub async fn search_hf_gguf_models(query: String, offset: Option<u32>, limit: Option<u32>) -> Result<Vec<HfModelSummary>, String> {
    huggingface::search_gguf_models(&query, offset.unwrap_or(0), limit.unwrap_or(20)).await
}

#[tauri::command]
pub async fn get_hf_model_files(model_id: String) -> Result<Vec<HfModelFile>, String> {
    huggingface::get_model_files(&model_id).await
}

#[tauri::command]
pub async fn download_hf_model_file(
    app: AppHandle,
    model_id: String,
    file_name: String,
    dest_dir: String,
) -> Result<String, String> {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<HfDownloadProgress>();

    let app_clone = app.clone();
    tokio::spawn(async move {
        while let Some(progress) = rx.recv().await {
            let _ = app_clone.emit("hf-download-progress", &progress);
        }
    });

    let dest = std::path::PathBuf::from(&dest_dir);
    let result = huggingface::download_model_file(&model_id, &file_name, &dest, tx).await?;
    Ok(result.to_string_lossy().to_string())
}
