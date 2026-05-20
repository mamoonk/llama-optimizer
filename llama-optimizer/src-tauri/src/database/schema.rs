use rusqlite::Connection;

pub fn initialize(db: &Connection) -> Result<(), String> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS hardware_profiles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            machine_uid TEXT NOT NULL,
            cpu_brand TEXT,
            cpu_cores INTEGER,
            cpu_logical INTEGER,
            memory_gb REAL,
            gpu_json TEXT,
            storage_json TEXT,
            runtime_json TEXT,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS benchmark_sessions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            hardware_profile_id INTEGER REFERENCES hardware_profiles(id),
            model_path TEXT NOT NULL,
            model_json TEXT,
            mode TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS benchmark_results (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            session_id INTEGER NOT NULL REFERENCES benchmark_sessions(id) ON DELETE CASCADE,
            config_label TEXT NOT NULL,
            success INTEGER NOT NULL,
            tg_avg REAL,
            pp_avg REAL,
            duration_ms INTEGER,
            error TEXT,
            config_json TEXT,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS optimization_results (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            session_id INTEGER NOT NULL REFERENCES benchmark_sessions(id) ON DELETE CASCADE,
            mode TEXT NOT NULL,
            best_config_json TEXT,
            score REAL,
            ranked_json TEXT,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
    ").map_err(|e| format!("Schema error: {}", e))?;
    Ok(())
}
