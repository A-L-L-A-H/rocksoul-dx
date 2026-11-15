use rusqlite::{params, Connection};
use tauri::AppHandle;
use uuid::Uuid;

use crate::{db, models::Project};

pub fn query_projects(connection: &Connection) -> Result<Vec<Project>, String> {
    let mut statement = connection.prepare(
        "SELECT id, name, description, status FROM projects ORDER BY created_at DESC"
    ).map_err(|error| error.to_string())?;
    let rows = statement.query_map([], |row| Ok(Project {
        id: row.get(0)?,
        name: row.get(1)?,
        description: row.get(2)?,
        status: row.get(3)?,
    })).map_err(|error| error.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn list_projects(app: AppHandle) -> Result<Vec<Project>, String> {
    let connection = db::connect(&app)?;
    query_projects(&connection)
}

#[tauri::command]
pub fn create_project(app: AppHandle, name: String, description: Option<String>) -> Result<Project, String> {
    let clean_name = name.trim();
    if clean_name.is_empty() { return Err("Project name cannot be empty.".into()); }
    let description = description.unwrap_or_default();
    let id = Uuid::new_v4().to_string();
    let connection = db::connect(&app)?;
    connection.execute(
        "INSERT INTO projects (id, workspace_id, name, description) VALUES (?1, 'local', ?2, ?3)",
        params![id, clean_name, description],
    ).map_err(|error| error.to_string())?;
    db::record_event(&connection, "project", &format!("Created project {}", clean_name), "{}")?;

    let mut statement = connection.prepare("SELECT id, name, description, status FROM projects WHERE id = ?1")
        .map_err(|error| error.to_string())?;
    statement.query_row([id], |row| Ok(Project {
        id: row.get(0)?, name: row.get(1)?, description: row.get(2)?, status: row.get(3)?,
    })).map_err(|error| error.to_string())
}
