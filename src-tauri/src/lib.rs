// AI Toolbox — Rust backend
pub mod app_state;
pub mod commands;
pub mod db;
pub mod domain;
pub mod engines;
pub mod file_tools;
pub mod logs;
pub mod model_providers;
pub mod permissions;
pub mod plugins;
pub mod security;
pub mod services;

use app_state::AppState;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::Manager;

// ─── Tauri entry point ───

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {name}! Welcome to AI Toolbox MVP.")
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from("."));
            std::fs::create_dir_all(&data_dir).ok();
            let db_path = data_dir.join("ai-toolbox.db");

            let pool = db::DbPool::open(&db_path)
                .unwrap_or_else(|e| panic!("Failed to open database at {db_path:?}: {e}"));

            // Seed default settings if absent
            {
                let conn = pool.conn.lock().unwrap();
                let repo = db::repository::SettingRepo;
                if repo.get(&conn, "theme").unwrap().is_none() {
                    let _ = repo.set(
                        &conn,
                        &domain::app_setting::AppSetting {
                            key: "theme".into(),
                            value: serde_json::json!({"mode": "light"}),
                            updated_at: chrono::Utc::now(),
                        },
                    );
                }
                if repo.get(&conn, "log_retention_days").unwrap().is_none() {
                    let _ = repo.set(
                        &conn,
                        &domain::app_setting::AppSetting {
                            key: "log_retention_days".into(),
                            value: serde_json::json!({"days": 30}),
                            updated_at: chrono::Utc::now(),
                        },
                    );
                }
            }

            app.manage(AppState { db: Arc::new(pool) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            // Models
            commands::models::list_providers,
            commands::models::create_provider,
            commands::models::update_provider,
            commands::models::delete_provider,
            commands::models::list_configs,
            commands::models::create_config,
            commands::models::update_config,
            commands::models::delete_config,
            commands::models::list_secret_refs,
            commands::models::create_secret_ref,
            commands::models::delete_secret_ref,
            // Prompts
            commands::prompts::list_prompts,
            commands::prompts::create_prompt,
            commands::prompts::update_prompt,
            commands::prompts::delete_prompt,
            // Skills
            commands::skills::list_skills,
            commands::skills::create_skill,
            commands::skills::update_skill,
            commands::skills::delete_skill,
            commands::skills::add_skill_step,
            commands::skills::delete_skill_step,
            commands::skills::add_skill_test_case,
            commands::skills::delete_skill_test_case,
            commands::skills::run_skill_test,
            // Agents
            commands::agents::list_agents,
            commands::agents::create_agent,
            commands::agents::update_agent,
            commands::agents::delete_agent,
            commands::agents::run_agent_test,
            // Workflows
            commands::workflows::list_workflows,
            commands::workflows::create_workflow,
            commands::workflows::update_workflow,
            commands::workflows::delete_workflow,
            commands::workflows::add_workflow_node,
            commands::workflows::delete_workflow_node,
            commands::workflows::run_workflow,
            commands::workflows::list_run_logs,
            commands::workflows::get_run_log,
            commands::workflows::get_run_step_logs,
            commands::workflows::list_audit_logs,
            // Plugins
            commands::plugins::list_plugins,
            commands::plugins::get_plugin_manifest,
            // Settings
            commands::settings::get_setting,
            commands::settings::set_setting,
            commands::settings::list_settings,
            // File tools / translator (placeholders)
            commands::file_tools::list_file_jobs,
            commands::translator::list_translation_jobs,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AI Toolbox");
}
