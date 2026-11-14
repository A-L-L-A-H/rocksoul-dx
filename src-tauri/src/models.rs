use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Issue {
    pub id: String,
    pub issue_key: String,
    pub title: String,
    pub description: String,
    pub priority: String,
    pub status: String,
    pub assignee: String,
    pub repository_id: Option<String>,
    pub repository_name: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct Repository {
    pub id: String,
    pub name: String,
    pub path: String,
    pub remote_url: String,
    pub default_branch: String,
    pub branch: String,
}

#[derive(Debug, Serialize)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub role: String,
    pub provider: String,
    pub executable: String,
    pub available: bool,
    pub status: String,
    pub capability: String,
}

#[derive(Debug, Serialize)]
pub struct Event {
    pub id: String,
    pub kind: String,
    pub message: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct DashboardStats {
    pub active: i64,
    pub blocked: i64,
    pub running: i64,
    pub review: i64,
}

#[derive(Debug, Serialize)]
pub struct Dashboard {
    pub stats: DashboardStats,
    pub issues: Vec<Issue>,
    pub repositories: Vec<Repository>,
    pub agents: Vec<Agent>,
    pub events: Vec<Event>,
}

#[derive(Debug, Serialize)]
pub struct GitSnapshot {
    pub name: String,
    pub branch: String,
    pub view: String,
    pub output: String,
}

#[derive(Debug, Serialize)]
pub struct AgentRun {
    pub id: String,
    pub status: String,
    pub agent_name: String,
    pub worktree_path: String,
    pub branch_name: String,
}

#[derive(Debug, Serialize)]
pub struct AgentRunRecord {
    pub id: String,
    pub agent_name: String,
    pub provider: String,
    pub repository_name: String,
    pub issue_key: Option<String>,
    pub status: String,
    pub branch_name: String,
    pub worktree_path: String,
    pub exit_code: Option<i64>,
    pub started_at: String,
}

#[derive(Debug, Serialize)]
pub struct Milestone {
    pub id: String,
    pub project_id: String,
    pub project_name: String,
    pub title: String,
    pub description: String,
    pub due_at: Option<String>,
    pub status: String,
}
