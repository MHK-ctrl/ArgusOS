mod commands;

use argus_runtime::ArgusService;
use std::sync::Arc;
use tauri::Manager;

/// Shared application state.
pub struct AppState {
    pub service: Arc<ArgusService>,
}

pub fn run() {
    let data_dir = match std::env::var_os("ARGUS_HOME") {
        Some(explicit) => std::path::PathBuf::from(explicit),
        None => match argus_core::config::default_data_dir() {
            Ok(dir) => dir,
            Err(err) => {
                eprintln!("ArgusOS cannot determine a data directory: {err}");
                std::process::exit(1);
            }
        },
    };

    let service = match ArgusService::open(&data_dir) {
        Ok(service) => service,
        Err(err) => {
            eprintln!(
                "ArgusOS could not open its database at {}: {err}",
                data_dir.display()
            );
            std::process::exit(1);
        }
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState { service })
        .invoke_handler(tauri::generate_handler![
            commands::status,
            commands::doctor,
            commands::reveal_path,
            commands::list_folders,
            commands::add_folder,
            commands::remove_folder,
            commands::set_folder_enabled,
            commands::index_folder,
            commands::index_all,
            commands::search,
            commands::document_text,
            commands::list_conversations,
            commands::create_conversation,
            commands::conversation_messages,
            commands::delete_conversation,
            commands::chat_send,
            commands::chat_cancel,
            commands::preview_context,
            commands::list_memories,
            commands::create_memory,
            commands::update_memory,
            commands::delete_memory,
            commands::export_memories,
            commands::search_memories,
            commands::list_projects,
            commands::create_project,
            commands::update_project,
            commands::delete_project,
            commands::link_folder,
            commands::unlink_folder,
            commands::list_providers,
            commands::add_provider,
            commands::remove_provider,
            commands::check_provider,
            commands::get_config,
            commands::save_config,
            commands::list_agents,
            commands::agent_run,
            commands::cancel_run,
            commands::list_runs,
            commands::list_activity,
            commands::clear_activity,
            commands::export_activity,
            commands::preview_retention,
            commands::apply_retention,
            commands::list_proposals,
            commands::apply_proposal,
            commands::reject_proposal,
            commands::request_file_access,
            commands::agent_read_file,
            commands::pending_permissions,
            commands::resolve_permission,
        ])
        .setup(|app| {
            // A visible window is created by the config; nothing else starts in
            // the background. No timers, no polling, no model process.
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_focus();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running ArgusOS");
}
