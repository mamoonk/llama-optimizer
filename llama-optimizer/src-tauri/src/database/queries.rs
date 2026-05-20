use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use crate::types::HardwareInfo;
use crate::benchmark::runner::RunResult;
use crate::optimizer::candidate::OptimizationResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    pub id: i64,
    pub model_path: String,
    pub model_name: String,
    pub mode: String,
    pub result_count: usize,
    pub success_count: usize,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FullSession {
    pub id: i64,
    pub hardware_profile_id: i64,
    pub model_path: String,
    pub model_json: Option<String>,
    pub mode: String,
    pub created_at: String,
    pub results: Vec<RunResult>,
    pub hardware: Option<HardwareInfo>,
    pub optimization: Option<OptimizationResult>,
}

pub fn db_path() -> Result<std::path::PathBuf, String> {
    let mut p = std::env::current_exe().map_err(|e| format!("Exe path: {}", e))?;
    p.pop();
    p.push("llama_optimizer.db");
    Ok(p)
}

pub fn open_db() -> Result<Connection, String> {
    let path = db_path()?;
    let conn = Connection::open(&path).map_err(|e| format!("Open DB: {}", e))?;
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")
        .map_err(|e| format!("Pragma: {}", e))?;
    super::schema::initialize(&conn)?;
    Ok(conn)
}

pub fn save_hardware_profile(conn: &Connection, hw: &HardwareInfo) -> Result<i64, String> {
    let gpu_json = serde_json::to_string(&hw.gpus).unwrap_or_default();
    let storage_json = serde_json::to_string(&hw.storage).unwrap_or_default();
    let runtime_json = serde_json::to_string(&hw.runtime).unwrap_or_default();
    conn.execute(
        "INSERT INTO hardware_profiles (machine_uid, cpu_brand, cpu_cores, cpu_logical, memory_gb, gpu_json, storage_json, runtime_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![hw.machine_uid, hw.cpu.brand, hw.cpu.physical_cores, hw.cpu.logical_cores, hw.memory.total_gb, gpu_json, storage_json, runtime_json],
    ).map_err(|e| format!("Insert hardware: {}", e))?;
    Ok(conn.last_insert_rowid())
}

pub fn save_session(conn: &Connection, hw_id: i64, model_path: &str, model_json: Option<&str>, mode: &str, results: &[RunResult]) -> Result<i64, String> {
    conn.execute(
        "INSERT INTO benchmark_sessions (hardware_profile_id, model_path, model_json, mode) VALUES (?1, ?2, ?3, ?4)",
        params![hw_id, model_path, model_json, mode],
    ).map_err(|e| format!("Insert session: {}", e))?;
    let session_id = conn.last_insert_rowid();
    for r in results {
        let config_json = r.config_label.clone();
        conn.execute(
            "INSERT INTO benchmark_results (session_id, config_label, success, tg_avg, pp_avg, duration_ms, error, config_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![session_id, r.config_label, r.success as i32, r.output.as_ref().map(|o| o.tg_avg), r.output.as_ref().map(|o| o.pp_avg), r.duration_ms, r.error, config_json],
        ).map_err(|e| format!("Insert result: {}", e))?;
    }
    Ok(session_id)
}

pub fn save_optimization(conn: &Connection, session_id: i64, opt: &OptimizationResult) -> Result<(), String> {
    let best_json = serde_json::to_string(&opt.best).unwrap_or_default();
    let ranked_json = serde_json::to_string(&opt.ranked).unwrap_or_default();
    conn.execute(
        "INSERT INTO optimization_results (session_id, mode, best_config_json, score, ranked_json) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![session_id, opt.mode_label, best_json, opt.best.score, ranked_json],
    ).map_err(|e| format!("Insert optimization: {}", e))?;
    Ok(())
}

pub fn list_sessions(conn: &Connection) -> Result<Vec<SessionSummary>, String> {
    let mut stmt = conn.prepare(
        "SELECT bs.id, bs.model_path, bs.mode, bs.created_at,
                (SELECT COUNT(*) FROM benchmark_results WHERE session_id = bs.id) as result_count,
                (SELECT COUNT(*) FROM benchmark_results WHERE session_id = bs.id AND success = 1) as success_count
         FROM benchmark_sessions bs ORDER BY bs.id DESC"
    ).map_err(|e| format!("Prepare list: {}", e))?;
    let rows = stmt.query_map([], |row| {
        let model_path: String = row.get(1)?;
        let model_name = model_path.rsplit('\\').next().unwrap_or(&model_path).rsplit('/').next().unwrap_or(&model_path).to_string();
        Ok(SessionSummary {
            id: row.get(0)?,
            model_path,
            model_name,
            mode: row.get(2)?,
            created_at: row.get(3)?,
            result_count: row.get::<_, i32>(4)? as usize,
            success_count: row.get::<_, i32>(5)? as usize,
        })
    }).map_err(|e| format!("Query list: {}", e))?;
    let mut sessions = Vec::new();
    for row in rows {
        sessions.push(row.map_err(|e| format!("Row: {}", e))?);
    }
    Ok(sessions)
}

pub fn load_session(conn: &Connection, session_id: i64) -> Result<FullSession, String> {
    let mut stmt = conn.prepare(
        "SELECT id, hardware_profile_id, model_path, model_json, mode, created_at FROM benchmark_sessions WHERE id = ?1"
    ).map_err(|e| format!("Prepare session: {}", e))?;
    let session = stmt.query_row(params![session_id], |row| {
        Ok(FullSession {
            id: row.get(0)?,
            hardware_profile_id: row.get(1)?,
            model_path: row.get(2)?,
            model_json: row.get(3)?,
            mode: row.get(4)?,
            created_at: row.get(5)?,
            results: Vec::new(),
            hardware: None,
            optimization: None,
        })
    }).map_err(|e| format!("Query session: {}", e))?;

    let mut rstmt = conn.prepare(
        "SELECT config_label, success, tg_avg, pp_avg, duration_ms, error, config_json FROM benchmark_results WHERE session_id = ?1 ORDER BY id"
    ).map_err(|e| format!("Prepare results: {}", e))?;
    let results: Vec<RunResult> = rstmt.query_map(params![session_id], |row| {
        let success: i32 = row.get(1)?;
        Ok(RunResult {
            config_label: row.get(0)?,
            success: success != 0,
            output: None,
            error: row.get(5)?,
            duration_ms: row.get::<_, i64>(4)? as u64,
        })
    }).map_err(|e| format!("Query results: {}", e))?
    .filter_map(|r| r.ok())
    .collect();

    let mut ostmt = conn.prepare(
        "SELECT best_config_json, score, ranked_json FROM optimization_results WHERE session_id = ?1 LIMIT 1"
    ).map_err(|e| format!("Prepare opt: {}", e))?;
    let optimization = ostmt.query_row(params![session_id], |row| {
        let ranked_str: String = row.get(2)?;
        let ranked: Vec<crate::optimizer::candidate::ScoredConfig> = serde_json::from_str(&ranked_str).unwrap_or_default();
        Ok(OptimizationResult {
            best: serde_json::from_str(&row.get::<_, String>(0)?).unwrap_or_else(|_| crate::optimizer::candidate::ScoredConfig {
                config: crate::benchmark::config::SingleBenchConfig {
                    threads: 0, threads_batch: None, gpu_layers: 0, batch_size: 0,
                    ubatch_size: 0, flash_attn: false, cache_type_k: String::new(),
                    cache_type_v: String::new(), ctx_size: 0, numa: false, cont_batching: false,
                },
                tg_avg: 0.0, pp_avg: 0.0, memory_gb: 0.0, score: 0.0, is_measured: false,
            }),
            ranked,
            total_measured: 0,
            total_candidates: 0,
            mode_label: String::new(),
        })
    }).ok();

    Ok(FullSession {
        results,
        optimization,
        ..session
    })
}

pub fn delete_session(conn: &Connection, session_id: i64) -> Result<(), String> {
    conn.execute("DELETE FROM benchmark_results WHERE session_id = ?1", params![session_id])
        .map_err(|e| format!("Delete results: {}", e))?;
    conn.execute("DELETE FROM optimization_results WHERE session_id = ?1", params![session_id])
        .map_err(|e| format!("Delete optimizations: {}", e))?;
    conn.execute("DELETE FROM benchmark_sessions WHERE id = ?1", params![session_id])
        .map_err(|e| format!("Delete session: {}", e))?;
    Ok(())
}
