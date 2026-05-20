use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;

const HF_API: &str = "https://huggingface.co/api/models";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HfModelSummary {
    pub id: String,
    pub model_id: String,
    pub last_modified: String,
    pub downloads: i64,
    pub likes: i64,
    pub size: i64,
    pub pipeline_tag: Option<String>,
    pub library_name: Option<String>,
    pub gguf_files: i32,
}

#[derive(Debug, Deserialize)]
struct HfApiCard {
    id: String,
    #[serde(default)]
    downloads: i64,
    #[serde(default)]
    likes: i64,
    last_modified: Option<String>,
    pipeline_tag: Option<String>,
    library_name: Option<String>,
    #[serde(default)]
    size: i64,
    #[serde(default)]
    siblings: Vec<HfApiFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HfModelFile {
    pub name: String,
    pub size_bytes: i64,
    pub size_label: String,
}

#[derive(Debug, Deserialize)]
struct HfApiFile {
    rfilename: String,
    size: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HfDownloadProgress {
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: f64,
    pub speed_mbps: f64,
}

pub async fn search_gguf_models(query: &str, offset: u32, limit: u32) -> Result<Vec<HfModelSummary>, String> {
    let search_q = if query.trim().is_empty() {
        "gguf".to_string()
    } else {
        format!("gguf {}", query.trim())
    };

    let url = format!(
        "{}/?search={}&sort=downloads&direction=-1&limit={}&offset={}",
        HF_API,
        urlencoding(&search_q),
        limit,
        offset
    );
    let resp = reqwest::get(&url)
        .await
        .map_err(|e| format!("HF search request failed: {}", e))?;
    let cards: Vec<HfApiCard> = resp
        .json()
        .await
        .map_err(|e| format!("HF search parse failed: {}", e))?;

    Ok(cards
        .into_iter()
        .map(|c| {
            let gguf_count = c.siblings.iter().filter(|f| f.rfilename.ends_with(".gguf")).count() as i32;
            HfModelSummary {
                model_id: c.id.clone(),
                id: c.id.rsplit('/').next().unwrap_or(&c.id).to_string(),
                last_modified: c.last_modified.unwrap_or_default(),
                downloads: c.downloads,
                likes: c.likes,
                size: c.size,
                pipeline_tag: c.pipeline_tag,
                library_name: c.library_name,
                gguf_files: gguf_count,
            }
        })
        .collect())
}

pub async fn get_model_files(model_id: &str) -> Result<Vec<HfModelFile>, String> {
    let url = format!("{}/{}", HF_API, model_id);
    let resp = reqwest::get(&url)
        .await
        .map_err(|e| format!("HF model info request failed: {}", e))?;
    #[derive(Deserialize)]
    struct ModelInfo {
        siblings: Vec<HfApiFile>,
    }
    let info: ModelInfo = resp
        .json()
        .await
        .map_err(|e| format!("HF model info parse failed: {}", e))?;

    let files: Vec<HfModelFile> = info
        .siblings
        .into_iter()
        .filter(|f| f.rfilename.ends_with(".gguf"))
        .map(|f| {
            let size = f.size.unwrap_or(0);
            HfModelFile {
                name: f.rfilename,
                size_bytes: size,
                size_label: if size > 1_000_000_000 {
                    format!("{:.1} GB", size as f64 / 1_000_000_000.0)
                } else if size > 1_000_000 {
                    format!("{:.1} MB", size as f64 / 1_000_000.0)
                } else {
                    format!("{:.1} KB", size as f64 / 1_000.0)
                },
            }
        })
        .collect();
    Ok(files)
}

pub async fn download_model_file(
    model_id: &str,
    file_name: &str,
    dest_dir: &std::path::Path,
    progress_tx: tokio::sync::mpsc::UnboundedSender<HfDownloadProgress>,
) -> Result<std::path::PathBuf, String> {
    let url = format!("https://huggingface.co/{}/resolve/main/{}", model_id, file_name);
    let dest = dest_dir.join(file_name);

    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Create dir: {}", e))?;
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(3600))
        .build()
        .map_err(|e| format!("Client build: {}", e))?;

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Download request failed: {}", e))?;

    let total_size = resp.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;
    let start = std::time::Instant::now();
    let mut last_progress = std::time::Instant::now();

    let mut file = tokio::fs::File::create(&dest)
        .await
        .map_err(|e| format!("Create file: {}", e))?;

    let mut buf = Vec::with_capacity(2_000_000);
    let mut stream = resp;
    while let Ok(Some(chunk)) = stream.chunk().await {
        buf.extend_from_slice(&chunk);
        downloaded += chunk.len() as u64;

        if buf.len() >= 1_000_000 || last_progress.elapsed() >= std::time::Duration::from_millis(500) {
            file.write_all(&buf).await.map_err(|e| format!("Write buffer: {}", e))?;
            buf.clear();

            let elapsed = start.elapsed().as_secs_f64().max(0.001);
            let speed_mbps = (downloaded as f64 / elapsed) / 1_000_000.0;
            if last_progress.elapsed() >= std::time::Duration::from_millis(200) {
                let _ = progress_tx.send(HfDownloadProgress {
                    downloaded_bytes: downloaded,
                    total_bytes: total_size,
                    percent: if total_size > 0 { (downloaded as f64 / total_size as f64) * 100.0 } else { 0.0 },
                    speed_mbps,
                });
                last_progress = std::time::Instant::now();
            }
        }
    }

    if !buf.is_empty() {
        file.write_all(&buf).await.map_err(|e| format!("Write final buffer: {}", e))?;
    }

    let elapsed = start.elapsed().as_secs_f64().max(0.001);
    let speed_mbps = (downloaded as f64 / elapsed) / 1_000_000.0;
    let _ = progress_tx.send(HfDownloadProgress {
        downloaded_bytes: downloaded,
        total_bytes: total_size,
        percent: 100.0,
        speed_mbps,
    });

    file.flush().await.map_err(|e| format!("Flush file: {}", e))?;
    Ok(dest)
}

fn urlencoding(s: &str) -> String {
    s.replace(' ', "%20")
}
