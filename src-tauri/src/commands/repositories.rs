use std::{path::Path, process::Command};
use rusqlite::{params, Connection};
use tauri::AppHandle;
use uuid::Uuid;

use crate::{db, models::{GitSnapshot, Repository}};

fn git_output(path: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git").arg("-C").arg(path).args(args).output()
        .map_err(|error| format!("Unable to start Git: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn query_repositories(connection: &Connection) -> Result<Vec<Repository>, String> {
    let mut statement = connection.prepare(
        "SELECT id, name, path, remote_url, default_branch FROM repositories ORDER BY name COLLATE NOCASE"
    ).map_err(|error| error.to_string())?;
    let rows = statement.query_map([], |row| Ok((
        row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?,
        row.get::<_, String>(3)?, row.get::<_, String>(4)?
    ))).map_err(|error| error.to_string())?;

    let mut repositories = Vec::new();
    for row in rows {
        let (id, name, path, remote_url, default_branch) = row.map_err(|error| error.to_string())?;
        let branch = git_output(Path::new(&path), &["branch", "--show-current"]).unwrap_or_else(|_| default_branch.clone());
        repositories.push(Repository { id, name, path, remote_url, default_branch, branch });
    }
    Ok(repositories)
}

#[tauri::command]
pub fn list_repositories(app: AppHandle) -> Result<Vec<Repository>, String> {
    let connection = db::connect(&app)?;
    query_repositories(&connection)
}

#[tauri::command]
pub fn add_repository(app: AppHandle, path: String) -> Result<Repository, String> {
    let requested = Path::new(path.trim());
    if !requested.exists() || !requested.is_dir() {
        return Err("Choose an existing local directory.".into());
    }
    let canonical = requested.canonicalize().map_err(|error| error.to_string())?;
    let root = git_output(&canonical, &["rev-parse", "--show-toplevel"])
        .map_err(|_| "This directory is not inside a Git repository.".to_string())?;
    let root_path = Path::new(&root).canonicalize().map_err(|error| error.to_string())?;
    let name = root_path.file_name().and_then(|value| value.to_str()).unwrap_or("repository").to_string();
    let branch = git_output(&root_path, &["branch", "--show-current"]).unwrap_or_else(|_| "HEAD".into());
    let remote_url = git_output(&root_path, &["remote", "get-url", "origin"]).unwrap_or_default();
    let id = Uuid::new_v4().to_string();
    let connection = db::connect(&app)?;

    connection.execute(
        "INSERT OR IGNORE INTO repositories (id, workspace_id, name, path, remote_url, default_branch) VALUES (?1, 'local', ?2, ?3, ?4, ?5)",
        params![id, name, root_path.to_string_lossy().to_string(), remote_url, if branch.is_empty() { "main" } else { &branch }],
    ).map_err(|error| error.to_string())?;

    let existing_id: String = connection.query_row(
        "SELECT id FROM repositories WHERE path = ?1",
        [root_path.to_string_lossy().to_string()],
        |row| row.get(0),
    ).map_err(|error| error.to_string())?;
    db::record_event(&connection, "git", &format!("Registered repository {}", name), "{}")?;

    let repository = connection.query_row(
        "SELECT id, name, path, remote_url, default_branch FROM repositories WHERE id = ?1",
        [existing_id],
        |row| Ok(Repository {
            id: row.get(0)?, name: row.get(1)?, path: row.get(2)?, remote_url: row.get(3)?,
            default_branch: row.get(4)?, branch: branch.clone(),
        }),
    ).map_err(|error| error.to_string())?;
    Ok(repository)
}

#[tauri::command]
pub fn git_snapshot(app: AppHandle, repository_id: String, view: Option<String>) -> Result<GitSnapshot, String> {
    let connection = db::connect(&app)?;
    let (name, path, default_branch): (String, String, String) = connection.query_row(
        "SELECT name, path, default_branch FROM repositories WHERE id = ?1",
        [repository_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    ).map_err(|_| "Repository is not registered.".to_string())?;

    let root = Path::new(&path);
    if !root.is_dir() { return Err("Repository directory is no longer available.".into()); }
    let branch = git_output(root, &["branch", "--show-current"]).unwrap_or(default_branch);
    let view = view.unwrap_or_else(|| "status".into());
    let args: &[&str] = match view.as_str() {
        "status" => &["status", "--short", "--branch"],
        "log" => &["log", "-8", "--oneline", "--decorate"],
        "diff" => &["diff", "--stat"],
        "branches" => &["branch", "--all", "--no-color"],
        _ => return Err("Unsupported Git inspection view.".into()),
    };
    let output = git_output(root, args)?;
    Ok(GitSnapshot { name, branch, view, output })
}
