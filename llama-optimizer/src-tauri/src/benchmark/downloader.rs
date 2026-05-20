use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadProgress {
    pub stage: String,
    pub percent: f64,
    pub message: String,
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct GithubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

fn platform_suffix() -> &'static str {
    #[cfg(target_os = "windows")]
    { "windows" }
    #[cfg(target_os = "linux")]
    { "linux" }
    #[cfg(target_os = "macos")]
    { "macos" }
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    { "unknown" }
}

fn arch_suffix() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    { "x86_64" }
    #[cfg(target_arch = "aarch64")]
    { "arm64" }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    { "unknown" }
}

pub async fn check_latest_release() -> Result<String, String> {
    let client = reqwest::Client::builder()
        .user_agent("LLM-Optimizer/0.1")
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let resp = client
        .get("https://api.github.com/repos/ggerganov/llama.cpp/releases/latest")
        .send()
        .await
        .map_err(|e| format!("Failed to fetch release info: {}", e))?;

    let release: GithubRelease = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse release info: {}", e))?;

    Ok(release.tag_name)
}

pub fn find_matching_asset<'a>(
    assets: &'a [GithubAsset],
    target_backend: &str,
) -> Option<&'a GithubAsset> {
    let suffix = format!("{}-{}-{}", platform_suffix(), arch_suffix(), target_backend);
    let alt_suffix = format!("{}-{}", platform_suffix(), arch_suffix());

    for asset in assets {
        let name = asset.name.to_lowercase();
        if name.contains(&suffix) && (name.ends_with(".zip") || name.ends_with(".tar.gz")) {
            return Some(asset);
        }
    }

    for asset in assets {
        let name = asset.name.to_lowercase();
        if name.contains(&alt_suffix) && (name.ends_with(".zip") || name.ends_with(".tar.gz")) {
            return Some(asset);
        }
    }

    None
}

pub async fn download_llama_cpp(
    install_dir: &Path,
    backend: &str,
    progress: tokio::sync::mpsc::UnboundedSender<DownloadProgress>,
) -> Result<PathBuf, String> {
    let _ = progress.send(DownloadProgress {
        stage: "checking".into(),
        percent: 0.0,
        message: "Checking latest release...".into(),
    });

    let client = reqwest::Client::builder()
        .user_agent("LLM-Optimizer/0.1")
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    let resp = client
        .get("https://api.github.com/repos/ggerganov/llama.cpp/releases/latest")
        .send()
        .await
        .map_err(|e| format!("Failed to fetch release: {}", e))?;

    let release: GithubRelease = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse release: {}", e))?;

    let _ = progress.send(DownloadProgress {
        stage: "finding_asset".into(),
        percent: 10.0,
        message: format!("Found release {}", release.tag_name),
    });

    let all_assets: Vec<GithubAsset> = release.assets;
    let asset = find_matching_asset(&all_assets, backend)
        .ok_or_else(|| format!("No matching asset for {} {} {}", platform_suffix(), arch_suffix(), backend))?;

    let _ = progress.send(DownloadProgress {
        stage: "downloading".into(),
        percent: 20.0,
        message: format!("Downloading {} ({:.1} MB)...", asset.name, asset.size as f64 / 1_000_000.0),
    });

    let download_resp = client
        .get(&asset.browser_download_url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {}", e))?;

    let total_size = download_resp.content_length().unwrap_or(asset.size);
    let mut downloaded: u64 = 0;
    let mut bytes = Vec::new();

    let mut stream = download_resp;
    while let Ok(Some(chunk)) = stream.chunk().await {
        bytes.extend_from_slice(&chunk);
        downloaded += chunk.len() as u64;
        let pct = 20.0 + (downloaded as f64 / total_size.max(1) as f64) * 60.0;
        let _ = progress.send(DownloadProgress {
            stage: "downloading".into(),
            percent: pct,
            message: format!("Downloading... {:.1}%", pct),
        });
    }

    let _ = progress.send(DownloadProgress {
        stage: "extracting".into(),
        percent: 80.0,
        message: "Extracting archive...".into(),
    });

    let llama_dir = install_dir.join("llama.cpp");
    std::fs::create_dir_all(&llama_dir)
        .map_err(|e| format!("Failed to create install dir: {}", e))?;

    if asset.name.ends_with(".zip") {
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
            .map_err(|e| format!("Failed to open zip: {}", e))?;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i)
                .map_err(|e| format!("Failed to read zip entry: {}", e))?;

            let outpath = llama_dir.join(file.name());

            if file.name().ends_with('/') {
                std::fs::create_dir_all(&outpath).ok();
            } else {
                if let Some(p) = outpath.parent() {
                    std::fs::create_dir_all(p).ok();
                }
                let mut outfile = std::fs::File::create(&outpath)
                    .map_err(|e| format!("Failed to create output file: {}", e))?;
                use std::io::copy;
                copy(&mut file, &mut outfile)
                    .map_err(|e| format!("Failed to extract file: {}", e))?;
            }
        }
    } else {
        return Err("Only .zip archives are currently supported for extraction".to_string());
    }

    let _ = progress.send(DownloadProgress {
        stage: "done".into(),
        percent: 100.0,
        message: format!("llama.cpp {} installed successfully", release.tag_name),
    });

    Ok(llama_dir)
}
