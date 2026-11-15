use rusqlite::{params, Connection, TransactionBehavior};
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

fn next_issue_key(connection: &Connection) -> Result<String, String> {
    let next_number: i64 = connection.query_row(
        "SELECT COALESCE(MAX(CAST(SUBSTR(issue_key, 4) AS INTEGER)), 0) + 1
         FROM issues
         WHERE issue_key GLOB 'DX-[0-9]*'",
        [],
        |row| row.get(0),
    ).map_err(|error| error.to_string())?;
    Ok(format!("DX-{next_number:03}"))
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

    let mut connection = db::connect(&app)?;
    let description = description.unwrap_or_default();
    let id = Uuid::new_v4().to_string();
    let issue_key;
    {
        // Serialize key allocation so two simultaneous creates cannot claim the same key.
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| error.to_string())?;
        issue_key = next_issue_key(&transaction)?;
        transaction.execute(
            "INSERT INTO issues (id, issue_key, title, description, priority, status) VALUES (?1, ?2, ?3, ?4, ?5, 'open')",
            params![id, issue_key, clean_title, description, chosen_priority],
        ).map_err(|error| error.to_string())?;
        db::record_event(&transaction, "issue", &format!("Created {} — {}", issue_key, clean_title), "{}")?;
        transaction.commit().map_err(|error| error.to_string())?;
    }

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

#[cfg(test)]
mod tests {
    use super::next_issue_key;
    use rusqlite::Connection;

    #[test]
    fn issue_key_allocation_uses_the_highest_existing_number_not_row_count() {
        let connection = Connection::open_in_memory().expect("SQLite should open");
        connection.execute_batch(include_str!("../../migrations/001_init.sql"))
            .expect("schema should apply");
        connection.execute(
            "INSERT INTO issues (id, issue_key, title) VALUES
             ('i1', 'DX-001', 'First'), ('i3', 'DX-003', 'Third')",
            [],
        ).expect("sample issues should insert");

        assert_eq!(next_issue_key(&connection).expect("key should allocate"), "DX-004");
        connection.execute("DELETE FROM issues WHERE id = 'i3'", [])
            .expect("issue should delete");
        assert_eq!(next_issue_key(&connection).expect("key should allocate"), "DX-002");
    }

    #[test]
    fn issue_key_allocation_starts_at_one_for_an_empty_workspace() {
        let connection = Connection::open_in_memory().expect("SQLite should open");
        connection.execute_batch(include_str!("../../migrations/001_init.sql"))
            .expect("schema should apply");

        assert_eq!(next_issue_key(&connection).expect("key should allocate"), "DX-001");
    }
}
