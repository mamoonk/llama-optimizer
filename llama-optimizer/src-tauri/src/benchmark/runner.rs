use serde::{Deserialize, Serialize};
use std::time::Duration;

use super::config::SingleBenchConfig;
use super::parser::BenchmarkOutput;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunResult {
    pub config_label: String,
    pub success: bool,
    pub output: Option<BenchmarkOutput>,
    pub error: Option<String>,
    pub duration_ms: u64,
}

pub fn find_llama_bench(app_dir: &std::path::Path) -> Option<std::path::PathBuf> {
    let candidates = [
        app_dir.join("llama.cpp").join("llama-bench.exe"),
        app_dir.join("llama.cpp").join("build").join("bin").join("llama-bench.exe"),
        app_dir.join("llama.cpp").join("build").join("bin").join("Release").join("llama-bench.exe"),
    ];

    for c in &candidates {
        if c.exists() {
            return Some(c.clone());
        }
    }

    if let Ok(path) = which_llama_bench() {
        return Some(path);
    }

    None
}

fn which_llama_bench() -> Result<std::path::PathBuf, String> {
    let output = std::process::Command::new("where")
        .arg("llama-bench")
        .output()
        .map_err(|e| format!("Failed to run where: {}", e))?;

    let path = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .map(|s| s.trim().to_string())
        .unwrap_or_default();

    if path.is_empty() {
        Err("llama-bench not found in PATH".to_string())
    } else {
        Ok(std::path::PathBuf::from(path))
    }
}

pub fn run_single_benchmark(
    bench_path: &std::path::Path,
    config: &SingleBenchConfig,
    model_path: &str,
    timeout: Duration,
) -> RunResult {
    let start = std::time::Instant::now();
    let args = config.to_llama_bench_args(model_path);

    let result = std::process::Command::new(bench_path)
        .args(&args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn();

    let mut child = match result {
        Ok(c) => c,
        Err(e) => {
            return RunResult {
                config_label: config.label(),
                success: false,
                output: None,
                error: Some(format!("Failed to spawn llama-bench: {}", e)),
                duration_ms: start.elapsed().as_millis() as u64,
            };
        }
    };

    let exit_status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    break None;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                let _ = child.kill();
                return RunResult {
                    config_label: config.label(),
                    success: false,
                    output: None,
                    error: Some(format!("Wait error: {}", e)),
                    duration_ms: start.elapsed().as_millis() as u64,
                };
            }
        }
    };

    let elapsed = start.elapsed().as_millis() as u64;

    match exit_status {
        Some(status) if status.success() => {
            let stdout = read_stdout(child.stdout.take());
            let stderr_str = read_stderr(child.stderr.take());
            match super::parser::parse_benchmark_output(&stdout) {
                Ok(parsed) => RunResult {
                    config_label: config.label(),
                    success: true,
                    output: Some(parsed),
                    error: None,
                    duration_ms: elapsed,
                },
                Err(e) => RunResult {
                    config_label: config.label(),
                    success: false,
                    output: None,
                    error: Some(format!("Parse error: {}.\nstdout: {}\nstderr: {}", e, &stdout[..stdout.len().min(500)], &stderr_str[..stderr_str.len().min(500)])),
                    duration_ms: elapsed,
                },
            }
        }
        Some(status) => {
            let stderr_str = read_stderr(child.stderr.take());
            RunResult {
                config_label: config.label(),
                success: false,
                output: None,
                error: Some(format!("llama-bench exited with code {}: {}", status.code().unwrap_or(-1), &stderr_str[..stderr_str.len().min(200)])),
                duration_ms: elapsed,
            }
        }
        None => {
            let _ = child.kill();
            RunResult {
                config_label: config.label(),
                success: false,
                output: None,
                error: Some("Benchmark timed out".to_string()),
                duration_ms: timeout.as_millis() as u64,
            }
        }
    }
}

fn read_stdout(stream: Option<std::process::ChildStdout>) -> String {
    let mut buf = String::new();
    if let Some(mut o) = stream {
        use std::io::Read;
        let _ = o.read_to_string(&mut buf);
    }
    buf
}

fn read_stderr(stream: Option<std::process::ChildStderr>) -> String {
    let mut buf = String::new();
    if let Some(mut o) = stream {
        use std::io::Read;
        let _ = o.read_to_string(&mut buf);
    }
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_llama_bench_nonexistent() {
        let result = find_llama_bench(std::path::Path::new("C:\\nonexistent_path"));
        assert!(result.is_none());
    }

    #[test]
    fn test_run_nonexistent_bench() {
        let config = SingleBenchConfig {
            threads: 8, threads_batch: None, gpu_layers: 99, batch_size: 2048,
            ubatch_size: 512, flash_attn: false, cache_type_k: "f16".into(),
            cache_type_v: "f16".into(), ctx_size: 8192, numa: false, cont_batching: false,
        };
        let result = run_single_benchmark(
            std::path::Path::new("C:\\nonexistent\\llama-bench.exe"),
            &config,
            "model.gguf",
            Duration::from_secs(5),
        );
        assert!(!result.success);
        assert!(result.error.is_some());
    }
}
