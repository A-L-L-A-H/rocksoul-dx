mod commands;
mod db;
mod models;

use commands::agents::AgentSupervisor;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AgentSupervisor::default())
        .setup(|app| {
            db::init(&app.handle()).map_err(std::io::Error::other)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::system::get_dashboard,
            commands::system::list_events,
            commands::issues::list_issues,
            commands::issues::create_issue,
            commands::issues::set_issue_status,
            commands::projects::list_projects,
            commands::projects::create_project,
            commands::milestones::list_milestones,
            commands::milestones::create_milestone,
            commands::milestones::set_milestone_status,
            commands::repositories::list_repositories,
            commands::repositories::add_repository,
            commands::repositories::git_snapshot,
            commands::agents::list_agents,
            commands::agents::list_agent_runs,
            commands::agents::start_agent_run,
            commands::agents::stop_agent_run
        ])
        .run(tauri::generate_context!())
        .expect("error while running ROCKSOUL - DX");
}
