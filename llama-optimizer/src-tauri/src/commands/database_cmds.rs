use crate::benchmark::runner::RunResult;
use crate::database::queries::{self, FullSession, SessionSummary};
use crate::optimizer::candidate::OptimizationResult;
use crate::types::HardwareInfo;

#[tauri::command]
pub fn save_benchmark_session(
    hardware: HardwareInfo,
    model_path: String,
    model_json: Option<String>,
    mode: String,
    results: Vec<RunResult>,
) -> Result<i64, String> {
    let conn = queries::open_db()?;
    let hw_id = queries::save_hardware_profile(&conn, &hardware)?;
    queries::save_session(&conn, hw_id, &model_path, model_json.as_deref(), &mode, &results)
}

#[tauri::command]
pub fn save_optimization_result(
    session_id: i64,
    opt: OptimizationResult,
) -> Result<(), String> {
    let conn = queries::open_db()?;
    queries::save_optimization(&conn, session_id, &opt)
}

#[tauri::command]
pub fn list_benchmark_sessions() -> Result<Vec<SessionSummary>, String> {
    let conn = queries::open_db()?;
    queries::list_sessions(&conn)
}

#[tauri::command]
pub fn load_benchmark_session(session_id: i64) -> Result<FullSession, String> {
    let conn = queries::open_db()?;
    queries::load_session(&conn, session_id)
}

#[tauri::command]
pub fn delete_benchmark_session(session_id: i64) -> Result<(), String> {
    let conn = queries::open_db()?;
    queries::delete_session(&conn, session_id)
}
