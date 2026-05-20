use crate::benchmark::config::SingleBenchConfig;
use crate::generator::generator::{generate_commands, GeneratedCommands};

#[tauri::command]
pub fn generate_startup_commands(
    config: SingleBenchConfig,
    model_path: String,
) -> GeneratedCommands {
    generate_commands(&config, &model_path)
}
