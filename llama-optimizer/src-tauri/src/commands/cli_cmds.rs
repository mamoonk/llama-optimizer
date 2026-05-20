use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc;

use crate::cli_runner::{CliFinished, CliOutput, CliProcess};

lazy_static::lazy_static! {
    static ref ABORT_FLAGS: Mutex<HashMap<String, Arc<AtomicBool>>> = Mutex::new(HashMap::new());
}

#[tauri::command]
pub async fn run_cli_command(
    app: AppHandle,
    command: String,
    args: Vec<String>,
    abort_id: String,
) -> Result<CliFinished, String> {
    let (tx, mut rx) = mpsc::unbounded_channel::<CliOutput>();

    let app_clone = app.clone();
    tokio::spawn(async move {
        while let Some(output) = rx.recv().await {
            let _ = app_clone.emit("cli-output", &output);
        }
    });

    let abort_flag = Arc::new(AtomicBool::new(false));
    ABORT_FLAGS.lock().unwrap().insert(abort_id.clone(), abort_flag.clone());

    let mut process = CliProcess::spawn(&command, &args, tx).await?;
    let start = std::time::Instant::now();

    loop {
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        if abort_flag.load(Ordering::Relaxed) {
            let _ = process.kill().await;
            let _ = app.emit("cli-finished", &CliFinished {
                exit_code: -1,
                elapsed_secs: start.elapsed().as_secs_f64(),
            });
            ABORT_FLAGS.lock().unwrap().remove(&abort_id);
            return Ok(CliFinished { exit_code: -1, elapsed_secs: start.elapsed().as_secs_f64() });
        }
        match process.child.try_wait() {
            Ok(Some(status)) => {
                let exit_code = status.code().unwrap_or(-1);
                let result = CliFinished {
                    exit_code,
                    elapsed_secs: start.elapsed().as_secs_f64(),
                };
                let _ = app.emit("cli-finished", &result);
                ABORT_FLAGS.lock().unwrap().remove(&abort_id);
                return Ok(result);
            }
            Ok(None) => continue,
            Err(_) => {
                let result = CliFinished { exit_code: -1, elapsed_secs: start.elapsed().as_secs_f64() };
                let _ = app.emit("cli-finished", &result);
                ABORT_FLAGS.lock().unwrap().remove(&abort_id);
                return Ok(result);
            }
        }
    }
}

#[tauri::command]
pub fn abort_cli_command(abort_id: String) -> Result<(), String> {
    if let Some(flag) = ABORT_FLAGS.lock().unwrap().get(&abort_id) {
        flag.store(true, Ordering::Relaxed);
    }
    Ok(())
}