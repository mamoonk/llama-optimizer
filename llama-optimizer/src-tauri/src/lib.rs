mod analyzer;
mod benchmark;
mod cli_runner;
mod commands;
mod database;
mod generator;
mod model_hub;
mod optimizer;
mod scanner;
mod types;

use commands::analyzer_cmds::*;
use commands::benchmark_cmds::*;
use commands::cli_cmds::*;
use commands::database_cmds::*;
use commands::generator_cmds::*;
use commands::model_hub_cmds::*;
use commands::optimizer_cmds::*;
use commands::scanner_cmds::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            scan_hardware,
            scan_cpu,
            scan_gpus,
            scan_memory,
            scan_storage,
            detect_runtimes,
            analyze_model,
            estimate_resources,
            find_max_context,
            get_benchmark_configs,
            run_benchmark,
            download_llama_cpp,
            check_llama_bench,
            run_synthetic_benchmarks,
            check_latest_release,
            run_optimization,
            generate_startup_commands,
            save_benchmark_session,
            save_optimization_result,
            list_benchmark_sessions,
            load_benchmark_session,
            delete_benchmark_session,
            search_hf_gguf_models,
            get_hf_model_files,
            download_hf_model_file,
            run_cli_command,
            abort_cli_command,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
