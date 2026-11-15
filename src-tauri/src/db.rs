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

    let interrupted = recover_interrupted_runs(&connection)?;
    if interrupted > 0 {
        record_event(
            &connection,
            "system",
            &format!("Recovered {} agent run(s) left active by an earlier shutdown", interrupted),
            "{}",
        )?;
    }
    Ok(())
}

pub fn recover_interrupted_runs(connection: &Connection) -> Result<usize, String> {
    let interrupted = connection.execute(
        "UPDATE agent_runs
         SET status = 'interrupted', finished_at = CURRENT_TIMESTAMP
         WHERE status IN ('running', 'stopping')",
        [],
    ).map_err(|error| error.to_string())?;

    connection.execute(
        "UPDATE worktrees
         SET status = 'interrupted'
         WHERE status = 'active'
           AND agent_run_id IN (SELECT id FROM agent_runs WHERE status = 'interrupted')",
        [],
    ).map_err(|error| error.to_string())?;

    connection.execute(
        "UPDATE issues
         SET status = 'open', updated_at = CURRENT_TIMESTAMP
         WHERE status = 'running'
           AND id IN (
             SELECT issue_id FROM agent_runs
             WHERE status = 'interrupted' AND issue_id IS NOT NULL
           )",
        [],
    ).map_err(|error| error.to_string())?;

    Ok(interrupted)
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

#[cfg(test)]
mod recovery_tests {
    use super::recover_interrupted_runs;
    use rusqlite::{params, Connection};

    #[test]
    fn startup_recovery_marks_runs_and_worktrees_interrupted_and_reopens_issues() {
        let connection = Connection::open_in_memory().expect("in-memory SQLite should open");
        connection.execute_batch(include_str!("../migrations/001_init.sql"))
            .expect("initial migration should apply");
        connection.execute("INSERT INTO workspaces (id, name) VALUES ('local', 'Local')", [])
            .expect("workspace should insert");
        connection.execute("INSERT INTO projects (id, workspace_id, name) VALUES ('p1', 'local', 'Project')", [])
            .expect("project should insert");
        connection.execute("INSERT INTO repositories (id, workspace_id, name, path) VALUES ('r1', 'local', 'Repo', '/repo')", [])
            .expect("repository should insert");
        connection.execute("INSERT INTO agents (id, name, role, provider, executable) VALUES ('codex', 'Commander', 'Build', 'codex', 'codex')", [])
            .expect("agent should insert");
        connection.execute("INSERT INTO issues (id, issue_key, title, status) VALUES ('i1', 'DX-001', 'Task', 'running')", [])
            .expect("issue should insert");
        connection.execute(
            "INSERT INTO agent_runs (id, agent_id, issue_id, repository_id, worktree_path, branch_name, prompt, status)
             VALUES ('run1', 'codex', 'i1', 'r1', '/worktree', 'rocksoul/run1', 'test', 'running')",
            [],
        ).expect("agent run should insert");
        connection.execute(
            "INSERT INTO worktrees (id, repository_id, agent_run_id, path, branch_name)
             VALUES ('w1', 'r1', 'run1', '/worktree', 'rocksoul/run1')",
            [],
        ).expect("worktree should insert");
        connection.execute(
            "INSERT INTO agent_runs (id, agent_id, repository_id, worktree_path, branch_name, prompt, status)
             VALUES ('run2', 'codex', 'r1', '/worktree-2', 'rocksoul/run2', 'test', 'stopping')",
            [],
        ).expect("stopping agent run should insert");
        connection.execute(
            "INSERT INTO worktrees (id, repository_id, agent_run_id, path, branch_name)
             VALUES ('w2', 'r1', 'run2', '/worktree-2', 'rocksoul/run2')",
            [],
        ).expect("second worktree should insert");

        assert_eq!(recover_interrupted_runs(&connection).expect("recovery should work"), 2);

        let run_status: String = connection.query_row("SELECT status FROM agent_runs WHERE id = 'run1'", [], |row| row.get(0)).unwrap();
        let worktree_status: String = connection.query_row("SELECT status FROM worktrees WHERE id = 'w1'", [], |row| row.get(0)).unwrap();
        let issue_status: String = connection.query_row("SELECT status FROM issues WHERE id = 'i1'", [], |row| row.get(0)).unwrap();

        assert_eq!(run_status, "interrupted");
        assert_eq!(worktree_status, "interrupted");
        assert_eq!(issue_status, "open");
        let stopping_status: String = connection.query_row("SELECT status FROM agent_runs WHERE id = 'run2'", [], |row| row.get(0)).unwrap();
        let second_worktree_status: String = connection.query_row("SELECT status FROM worktrees WHERE id = 'w2'", [], |row| row.get(0)).unwrap();
        assert_eq!(stopping_status, "interrupted");
        assert_eq!(second_worktree_status, "interrupted");

        // Recovery is safe to run more than once and does not re-count completed work.
        assert_eq!(recover_interrupted_runs(&connection).expect("second recovery should work"), 0);
    }
}
