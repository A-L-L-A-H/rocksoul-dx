use std::{
    collections::HashMap,
    env,
    fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};
use rusqlite::{params, Connection};
use serde_json::json;
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use crate::{db, models::{Agent, AgentRun, AgentRunRecord}};

#[derive(Default)]
pub struct AgentSupervisor {
    pub children: Arc<Mutex<HashMap<String, Child>>>,
}

impl Drop for AgentSupervisor {
    fn drop(&mut self) {
        if let Ok(mut children) = self.children.lock() {
            for child in children.values_mut() {
                let _ = child.kill();
            }
        }
    }
}

fn executable_available(name: &str) -> bool {
    if name.is_empty() { return false; }
    let Ok(path_value) = env::var("PATH") else { return false; };
    for directory in env::split_paths(&path_value) {
        let candidate = directory.join(name);
        if candidate.is_file() { return true; }
        #[cfg(windows)]
        if directory.join(format!("{name}.exe")).is_file() { return true; }
    }
    false
}

fn capability(provider: &str) -> &'static str {
    match provider {
        "codex" => "PLAN / EXECUTE",
        "claude" => "BUILD / REFACTOR",
        "opencode" => "TRACE / REPAIR",
        _ => "VALIDATE / REVIEW",
    }
}

fn build_agent_args(provider: &str, mission: &str) -> Result<Vec<String>, String> {
    match provider {
        "codex" => Ok(vec!["exec".into(), "--approve-for-me".into(), mission.into()]),
        "claude" => Ok(vec![
            "--print".into(),
            "--disallowedTools".into(),
            "Bash(git push:*)".into(),
            "Bash(git -C * push:*)".into(),
            "Bash(gh pr create:*)".into(),
            "Bash(gh release create:*)".into(),
            mission.into(),
        ]),
        "opencode" => Ok(vec!["run".into(), "--auto".into(), mission.into()]),
        _ => Err("Unsupported agent provider.".into()),
    }
}

pub fn query_agents(connection: &Connection) -> Result<Vec<Agent>, String> {
    let mut statement = connection.prepare(
        "SELECT id, name, role, provider, executable FROM agents WHERE enabled = 1 ORDER BY rowid"
    ).map_err(|error| error.to_string())?;
    let rows = statement.query_map([], |row| Ok((
        row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?,
        row.get::<_, String>(3)?, row.get::<_, String>(4)?
    ))).map_err(|error| error.to_string())?;

    let mut agents = Vec::new();
    for row in rows {
        let (id, name, role, provider, executable) = row.map_err(|error| error.to_string())?;
        let available = executable_available(&executable);
        let running: i64 = connection.query_row(
            "SELECT COUNT(*) FROM agent_runs WHERE agent_id = ?1 AND status IN ('running', 'stopping')",
            params![id], |row| row.get(0),
        ).map_err(|error| error.to_string())?;
        agents.push(Agent {
            id, name, role, provider: provider.clone(), executable, available,
            status: if running > 0 { "running".into() } else if available { "standby".into() } else { "offline".into() },
            capability: capability(&provider).into(),
        });
    }
    Ok(agents)
}

#[tauri::command]
pub fn list_agents(app: AppHandle) -> Result<Vec<Agent>, String> {
    let connection = db::connect(&app)?;
    query_agents(&connection)
}

fn stream_output<R: std::io::Read + Send + 'static>(
    reader: R,
    app: AppHandle,
    run_id: String,
    stream: &'static str,
) {
    thread::spawn(move || {
        for line in BufReader::new(reader).lines().map_while(Result::ok) {
            let _ = app.emit("agent-output", json!({
                "run_id": run_id,
                "stream": stream,
                "line": line
            }));
        }
    });
}

fn read_issue_context(connection: &Connection, issue_id: &str) -> Result<String, String> {
    connection.query_row(
        "SELECT issue_key, title, description FROM issues WHERE id = ?1",
        [issue_id],
        |row| Ok(format!("\n\nLinked issue: {} — {}\nAcceptance/context:\n{}", row.get::<_,String>(0)?, row.get::<_,String>(1)?, row.get::<_,String>(2)?)),
    ).map_err(|_| "The selected issue could not be found.".into())
}

#[tauri::command]
pub fn start_agent_run(
    app: AppHandle,
    supervisor: State<'_, AgentSupervisor>,
    repository_id: String,
    agent_id: String,
    issue_id: Option<String>,
    prompt: String,
    approved: bool,
) -> Result<AgentRun, String> {
    let clean_prompt = prompt.trim();
    if clean_prompt.is_empty() { return Err("An agent mission is required.".into()); }
    if !approved { return Err("Approve this agent run in ARENA before launching it.".into()); }

    let mut connection = db::connect(&app)?;
    let (agent_name, provider, executable): (String, String, String) = connection.query_row(
        "SELECT name, provider, executable FROM agents WHERE id = ?1 AND enabled = 1",
        [agent_id.clone()],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    ).map_err(|_| "Agent profile not found.".to_string())?;

    if !["codex", "claude", "opencode"].contains(&provider.as_str()) {
        return Err("This profile is a manual validation role and cannot launch a CLI process.".into());
    }
    if !executable_available(&executable) {
        return Err(format!("Native {} executable was not found on PATH. Install a native executable build and restart ROCKSOUL DX.", executable));
    }

    let (repository_path, repository_name): (String, String) = connection.query_row(
        "SELECT path, name FROM repositories WHERE id = ?1",
        [repository_id.clone()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    ).map_err(|_| "Repository is not registered.".to_string())?;
    if !Path::new(&repository_path).is_dir() { return Err("Repository folder is unavailable.".into()); }

    let mut mission = clean_prompt.to_string();
    if let Some(issue) = issue_id.as_deref() {
        mission.push_str(&read_issue_context(&connection, issue)?);
    }
    mission.push_str("\n\nROCKSOUL execution contract: work only in this assigned worktree, inspect before editing, run relevant tests, summarize changed files and validation results, and do not merge or push.");

    // Resolve and validate the adapter arguments before creating a worktree so an
    // unsupported adapter can never leave an orphaned Git worktree behind.
    let args = build_agent_args(&provider, &mission)?;

    let run_id = Uuid::new_v4().to_string();
    let branch_name = format!("rocksoul/agent-{}", &run_id[..8]);
    let app_data = db::db_path(&app)?;
    let worktree_root = app_data.parent().ok_or("Cannot resolve app data directory.")?.join("worktrees");
    let worktree_path: PathBuf = worktree_root.join(&repository_name).join(&run_id);
    fs::create_dir_all(worktree_path.parent().ok_or("Invalid worktree path.")?)
        .map_err(|error| error.to_string())?;

    let worktree_output = Command::new("git")
        .arg("-C").arg(&repository_path)
        .args(["worktree", "add", "-b", &branch_name])
        .arg(&worktree_path)
        .arg("HEAD")
        .output().map_err(|error| format!("Unable to start Git worktree: {error}"))?;
    if !worktree_output.status.success() {
        return Err(format!("Could not create isolated worktree: {}", String::from_utf8_lossy(&worktree_output.stderr).trim()));
    }

    {
        let transaction = connection.transaction().map_err(|error| error.to_string())?;
        transaction.execute(
            "INSERT INTO agent_runs (id, agent_id, issue_id, repository_id, worktree_path, branch_name, prompt, status, started_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'running', CURRENT_TIMESTAMP)",
            params![run_id, agent_id, issue_id, repository_id, worktree_path.to_string_lossy().to_string(), branch_name, mission],
        ).map_err(|error| error.to_string())?;
        transaction.execute(
            "INSERT INTO worktrees (id, repository_id, agent_run_id, path, branch_name) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![Uuid::new_v4().to_string(), repository_id, run_id, worktree_path.to_string_lossy().to_string(), branch_name],
        ).map_err(|error| error.to_string())?;
        transaction.execute(
            "INSERT INTO approvals (id, agent_run_id, action, details, status, resolved_at) VALUES (?1, ?2, 'agent_execution', ?3, 'approved', CURRENT_TIMESTAMP)",
            params![
                Uuid::new_v4().to_string(),
                run_id,
                json!({ "provider": provider, "scope": "isolated_git_worktree", "branch": branch_name }).to_string()
            ],
        ).map_err(|error| error.to_string())?;
        if let Some(issue) = issue_id.as_deref() {
            transaction.execute("UPDATE issues SET status = 'running', updated_at = CURRENT_TIMESTAMP WHERE id = ?1", [issue])
                .map_err(|error| error.to_string())?;
        }
        db::record_event(&transaction, "agent", &format!("{} started in isolated worktree for {}", agent_name, repository_name), "{}")?;
        transaction.commit().map_err(|error| error.to_string())?;
    }

    let mut process = Command::new(&executable);
    process.args(&args).current_dir(&worktree_path).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    if provider == "opencode" {
        let policy = json!({
            "permissions": [
                { "action": "*", "resource": "*", "effect": "allow" },
                { "action": "shell", "resource": "git push *", "effect": "deny" },
                { "action": "shell", "resource": "git -C * push *", "effect": "deny" },
                { "action": "shell", "resource": "gh pr create *", "effect": "deny" },
                { "action": "shell", "resource": "gh release create *", "effect": "deny" }
            ]
        });
        process.env("OPENCODE_CONFIG_CONTENT", policy.to_string());
    }

    let mut child = match process.spawn() {
        Ok(child) => child,
        Err(error) => {
            let _ = Command::new("git").arg("-C").arg(&repository_path).args(["worktree", "remove", "--force"]).arg(&worktree_path).output();
            let failed_db = db::connect(&app)?;
            failed_db.execute(
                "UPDATE agent_runs SET status = 'failed', finished_at = CURRENT_TIMESTAMP WHERE id = ?1",
                [&run_id],
            ).map_err(|db_error| db_error.to_string())?;
            failed_db.execute("UPDATE worktrees SET status = 'failed' WHERE agent_run_id = ?1", [&run_id])
                .map_err(|db_error| db_error.to_string())?;
            if let Some(issue) = issue_id.as_deref() {
                failed_db.execute("UPDATE issues SET status = 'blocked', updated_at = CURRENT_TIMESTAMP WHERE id = ?1", [issue])
                    .map_err(|db_error| db_error.to_string())?;
            }
            db::record_event(&failed_db, "agent", &format!("Could not start {}: {}", executable, error), "{}")?;
            return Err(format!("Could not start {executable}: {error}"));
        }
    };

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let child_pid = child.id();
    match supervisor.children.lock() {
        Ok(mut children) => { children.insert(run_id.clone(), child); }
        Err(_) => {
            let mut orphaned_child = child;
            let _ = orphaned_child.kill();
            let _ = Command::new("git").arg("-C").arg(&repository_path).args(["worktree", "remove", "--force"]).arg(&worktree_path).output();
            let failed_db = db::connect(&app)?;
            failed_db.execute("UPDATE agent_runs SET status = 'failed', finished_at = CURRENT_TIMESTAMP WHERE id = ?1", [&run_id])
                .map_err(|error| error.to_string())?;
            failed_db.execute("UPDATE worktrees SET status = 'failed' WHERE agent_run_id = ?1", [&run_id])
                .map_err(|error| error.to_string())?;
            return Err("Agent supervisor lock is unavailable; the child process was stopped.".into());
        }
    }

    if let Some(reader) = stdout { stream_output(reader, app.clone(), run_id.clone(), "stdout"); }
    if let Some(reader) = stderr { stream_output(reader, app.clone(), run_id.clone(), "stderr"); }

    let children = supervisor.children.clone();
    let monitor_app = app.clone();
    let monitor_run_id = run_id.clone();
    let monitor_issue_id = issue_id.clone();
    let monitor_db = app_data.clone();
    thread::spawn(move || {
        loop {
            let result = children.lock().ok().and_then(|mut guard| {
                guard.get_mut(&monitor_run_id).and_then(|process| process.try_wait().ok().flatten())
            });
            if let Some(exit) = result {
                if let Ok(mut guard) = children.lock() { guard.remove(&monitor_run_id); }
                if let Ok(connection) = Connection::open(&monitor_db) {
                    let current: String = connection.query_row(
                        "SELECT status FROM agent_runs WHERE id = ?1", [&monitor_run_id], |row| row.get(0)
                    ).unwrap_or_else(|_| "running".into());
                    let final_status = if current == "stopping" { "cancelled" } else if exit.success() { "review" } else { "failed" };
                    let _ = connection.execute(
                        "UPDATE agent_runs SET status = ?1, exit_code = ?2, finished_at = CURRENT_TIMESTAMP WHERE id = ?3",
                        params![final_status, exit.code(), monitor_run_id],
                    );
                    if let Some(issue_id) = monitor_issue_id.as_deref() {
                        let issue_status = if final_status == "review" { "review" } else if final_status == "failed" { "blocked" } else { "open" };
                        let _ = connection.execute(
                            "UPDATE issues SET status = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
                            params![issue_status, issue_id],
                        );
                    }
                    let _ = db::record_event(&connection, "agent", &format!("Agent run finished with status {}", final_status), "{}");
                    let _ = monitor_app.emit("agent-finished", json!({
                        "run_id": monitor_run_id,
                        "status": final_status,
                        "exit_code": exit.code()
                    }));
                }
                break;
            }
            thread::sleep(Duration::from_millis(400));
        }
    });

    let _ = app.emit("agent-launched", json!({ "run_id": run_id, "pid": child_pid }));
    Ok(AgentRun {
        id: run_id,
        status: "running".into(),
        agent_name,
        worktree_path: worktree_path.to_string_lossy().to_string(),
        branch_name,
    })
}

#[tauri::command]
pub fn stop_agent_run(
    app: AppHandle,
    supervisor: State<'_, AgentSupervisor>,
    run_id: String,
) -> Result<(), String> {
    let mut children = supervisor.children.lock().map_err(|_| "Agent supervisor is unavailable.")?;
    if !children.contains_key(&run_id) { return Err("Active agent process was not found.".into()); }
    let connection = db::connect(&app)?;
    connection.execute("UPDATE agent_runs SET status = 'stopping' WHERE id = ?1", [&run_id])
        .map_err(|error| error.to_string())?;
    let child = children.get_mut(&run_id).ok_or("Active agent process was not found.")?;
    child.kill().map_err(|error| format!("Could not stop agent process: {error}"))?;
    db::record_event(&connection, "agent", "Agent stop requested by user", "{}")
}

pub fn query_agent_runs(connection: &Connection) -> Result<Vec<AgentRunRecord>, String> {
    let mut statement = connection.prepare(
        "SELECT ar.id, a.name, a.provider, r.name, i.issue_key, ar.status,
                ar.branch_name, ar.worktree_path, ar.exit_code, COALESCE(ar.started_at, ar.created_at)
         FROM agent_runs ar
         JOIN agents a ON a.id = ar.agent_id
         JOIN repositories r ON r.id = ar.repository_id
         LEFT JOIN issues i ON i.id = ar.issue_id
         ORDER BY ar.created_at DESC LIMIT 40"
    ).map_err(|error| error.to_string())?;
    let rows = statement.query_map([], |row| Ok(AgentRunRecord {
        id: row.get(0)?,
        agent_name: row.get(1)?,
        provider: row.get(2)?,
        repository_name: row.get(3)?,
        issue_key: row.get(4)?,
        status: row.get(5)?,
        branch_name: row.get(6)?,
        worktree_path: row.get(7)?,
        exit_code: row.get(8)?,
        started_at: row.get(9)?,
    })).map_err(|error| error.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn list_agent_runs(app: AppHandle) -> Result<Vec<AgentRunRecord>, String> {
    let connection = db::connect(&app)?;
    query_agent_runs(&connection)
}

#[cfg(test)]
mod tests {
    use super::build_agent_args;

    #[test]
    fn supported_adapters_keep_the_prompt_as_one_argument() {
        let mission = "inspect this repository; do not interpolate shell syntax";
        for (provider, prefix) in [
            ("codex", vec!["exec", "--approve-for-me"]),
            ("claude", vec!["--print", "--disallowedTools", "Bash(git push:*)", "Bash(git -C * push:*)", "Bash(gh pr create:*)", "Bash(gh release create:*)"]),
            ("opencode", vec!["run", "--auto"]),
        ] {
            let args = build_agent_args(provider, mission).expect("adapter should be supported");
            assert_eq!(args.len(), prefix.len() + 1);
            assert_eq!(args.last().map(String::as_str), Some(mission));
            for (actual, expected) in args.iter().zip(prefix) {
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn unknown_adapter_is_rejected() {
        assert!(build_agent_args("unknown", "do work").is_err());
    }
}
