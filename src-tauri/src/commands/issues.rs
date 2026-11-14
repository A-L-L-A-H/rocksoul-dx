use rusqlite::{params, Connection};
use tauri::AppHandle;
use uuid::Uuid;

use crate::{db, models::Issue};

pub fn query_issues(connection: &Connection) -> Result<Vec<Issue>, String> {
    let mut statement = connection.prepare(
        "SELECT i.id, i.issue_key, i.title, i.description, i.priority, i.status, i.assignee,
                i.repository_id, r.name, i.updated_at
         FROM issues i LEFT JOIN repositories r ON r.id = i.repository_id
         ORDER BY i.updated_at DESC LIMIT 250"
    ).map_err(|error| error.to_string())?;

    let rows = statement.query_map([], |row| Ok(Issue {
        id: row.get(0)?,
        issue_key: row.get(1)?,
        title: row.get(2)?,
        description: row.get(3)?,
        priority: row.get(4)?,
        status: row.get(5)?,
        assignee: row.get(6)?,
        repository_id: row.get(7)?,
        repository_name: row.get(8)?,
        updated_at: row.get(9)?,
    })).map_err(|error| error.to_string())?;

    rows.collect::<Result<Vec<_>, _>>().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn list_issues(app: AppHandle) -> Result<Vec<Issue>, String> {
    let connection = db::connect(&app)?;
    query_issues(&connection)
}

#[tauri::command]
pub fn create_issue(
    app: AppHandle,
    title: String,
    description: Option<String>,
    priority: Option<String>,
) -> Result<Issue, String> {
    let clean_title = title.trim();
    if clean_title.is_empty() {
        return Err("Issue title cannot be empty.".into());
    }
    let chosen_priority = priority.unwrap_or_else(|| "P2".into());
    if !["P0", "P1", "P2", "P3"].contains(&chosen_priority.as_str()) {
        return Err("Priority must be P0, P1, P2, or P3.".into());
    }

    let connection = db::connect(&app)?;
    let count: i64 = connection.query_row("SELECT COUNT(*) FROM issues", [], |row| row.get(0))
        .map_err(|error| error.to_string())?;
    let issue_key = format!("DX-{:03}", count + 1);
    let id = Uuid::new_v4().to_string();
    let description = description.unwrap_or_default();

    connection.execute(
        "INSERT INTO issues (id, issue_key, title, description, priority, status) VALUES (?1, ?2, ?3, ?4, ?5, 'open')",
        params![id, issue_key, clean_title, description, chosen_priority],
    ).map_err(|error| error.to_string())?;
    db::record_event(&connection, "issue", &format!("Created {} — {}", issue_key, clean_title), "{}")?;

    let mut issues = query_issues(&connection)?;
    issues.drain(..).find(|issue| issue.id == id).ok_or_else(|| "Created issue could not be reloaded.".into())
}

#[tauri::command]
pub fn set_issue_status(app: AppHandle, issue_id: String, status: String) -> Result<(), String> {
    if !["open", "blocked", "running", "review", "done", "closed"].contains(&status.as_str()) {
        return Err("Unsupported issue status.".into());
    }
    let connection = db::connect(&app)?;
    let changed = connection.execute(
        "UPDATE issues SET status = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
        params![status, issue_id],
    ).map_err(|error| error.to_string())?;
    if changed == 0 { return Err("Issue not found.".into()); }
    db::record_event(&connection, "issue", &format!("Issue moved to {}", status.to_uppercase()), "{}")
}
