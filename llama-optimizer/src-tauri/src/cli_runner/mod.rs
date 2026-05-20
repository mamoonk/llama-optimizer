use serde::Serialize;
use std::process::Stdio;
use tokio::process::{Child, Command};
use tokio::sync::mpsc;
use tokio::io::AsyncBufReadExt;

#[derive(Debug, Clone, Serialize)]
pub struct CliOutput {
    pub line: String,
    pub is_error: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct CliFinished {
    pub exit_code: i32,
    pub elapsed_secs: f64,
}

pub struct CliProcess {
    pub child: Child,
}

impl CliProcess {
    pub async fn spawn(
        command: &str,
        args: &[String],
        tx: mpsc::UnboundedSender<CliOutput>,
    ) -> Result<Self, String> {
        let mut child = Command::new(command)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| format!("Failed to spawn process: {}", e))?;

        let stdout = child.stdout.take().ok_or("No stdout")?;
        let stderr = child.stderr.take().ok_or("No stderr")?;

        let tx_out = tx.clone();
        tokio::spawn(async move {
            let mut reader = tokio::io::BufReader::new(stdout).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                let _ = tx_out.send(CliOutput { line, is_error: false });
            }
        });

        let tx_err = tx.clone();
        tokio::spawn(async move {
            let mut reader = tokio::io::BufReader::new(stderr).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                let _ = tx_err.send(CliOutput { line, is_error: true });
            }
        });

        Ok(CliProcess { child })
    }

    #[allow(dead_code)]
    pub async fn wait_for_exit(mut self) -> Result<CliFinished, String> {
        let start = std::time::Instant::now();
        let status = self.child.wait().await.map_err(|e| format!("Process wait failed: {}", e))?;
        let exit_code = status.code().unwrap_or(-1);
        Ok(CliFinished {
            exit_code,
            elapsed_secs: start.elapsed().as_secs_f64(),
        })
    }

    pub async fn kill(&mut self) -> Result<(), String> {
        self.child.kill().await.map_err(|e| format!("Kill failed: {}", e))
    }
}