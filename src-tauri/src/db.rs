use rusqlite::{Connection, params};
use std::{fs, path::PathBuf};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

pub fn db_path(app: &AppHandle) -> Result<PathBuf, String> {
    let directory = app.path().app_data_dir().map_err(|error| error.to_string())?;
    fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    Ok(directory.join("rocksoul.sqlite3"))
}

pub fn connect(app: &AppHandle) -> Result<Connection, String> {
    let path = db_path(app)?;
    let connection = Connection::open(path).map_err(|error| error.to_string())?;
    connection.busy_timeout(std::time::Duration::from_secs(5)).map_err(|error| error.to_string())?;
    connection.pragma_update(None, "foreign_keys", "ON").map_err(|error| error.to_string())?;
    Ok(connection)
}

pub fn init(app: &AppHandle) -> Result<(), String> {
    let connection = connect(app)?;
    connection.pragma_update(None, "journal_mode", "WAL").map_err(|error| error.to_string())?;
    connection.execute_batch(include_str!("../migrations/001_init.sql")).map_err(|error| error.to_string())?;

    connection.execute(
        "INSERT OR IGNORE INTO workspaces (id, name, root_path) VALUES ('local', 'LOCAL WORKSPACE', NULL)",
        [],
    ).map_err(|error| error.to_string())?;

    let defaults = [
        ("codex", "COMMANDER", "ORCHESTRATION", "codex"),
        ("claude", "BUILDER", "IMPLEMENTATION", "claude"),
        ("opencode", "BUG HUNTER", "DEBUGGING", "opencode"),
        ("tester", "TESTER", "VALIDATION", "manual"),
    ];
    for (id, name, role, executable) in defaults {
        connection.execute(
            "INSERT OR IGNORE INTO agents (id, name, role, provider, executable) VALUES (?1, ?2, ?3, ?1, ?4)",
            params![id, name, role, executable],
        ).map_err(|error| error.to_string())?;
    }
    Ok(())
}

pub fn record_event(
    connection: &Connection,
    kind: &str,
    message: &str,
    metadata: &str,
) -> Result<(), String> {
    connection.execute(
        "INSERT INTO events (id, kind, message, metadata) VALUES (?1, ?2, ?3, ?4)",
        params![Uuid::new_v4().to_string(), kind, message, metadata],
    ).map_err(|error| error.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    #[test]
    fn initial_schema_creates_the_local_workflow_tables() {
        let connection = Connection::open_in_memory().expect("in-memory SQLite should open");
        connection.execute_batch(include_str!("../migrations/001_init.sql"))
            .expect("initial migration should apply");

        for table in ["workspaces", "projects", "repositories", "issues", "agents",
                      "agent_runs", "worktrees", "events", "approvals", "artifacts"] {
            let exists: i64 = connection.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [table],
                |row| row.get(0),
            ).expect("table lookup should work");
            assert_eq!(exists, 1, "missing table: {table}");
        }
    }
}
