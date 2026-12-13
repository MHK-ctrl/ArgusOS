//! The IPC surface.
//!
//! Every command is a thin translation layer: validate, call the service, map
//! the error to a string the UI can show. Business logic lives in
//! `argus-runtime` so the CLI and the app cannot diverge.

use crate::AppState;
use argus_core::config::ArgusConfig;
use argus_core::models::{
    ActivityKind, ActivityRecord, AgentRun, AgentSpec, Confidence, Conversation, Folder, Memory,
    MemoryKind, Message, Project, ProposalStatus, ProviderCheck, ProviderInfo, SearchHit,
    WriteProposal,
};
use argus_core::permissions::{Decision, PermissionRequest};
use argus_providers::is_loopback_url;
use argus_runtime::service::{NewMemoryInput, ProviderInput};
use argus_runtime::{
    ArgusEvent, ArgusService, ChatStart, ChatStartAck, ContextBundle, DoctorCheck, EventSink,
    StatusSnapshot, ToolOutcome,
};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

/// Turns runtime events into window events. This is the only place that knows
/// about Tauri's event bus.
struct TauriSink {
    app: AppHandle,
}

impl EventSink for TauriSink {
    fn emit(&self, event: &ArgusEvent) {
        let _ = self.app.emit("argus:event", event.clone());
    }
}

fn sink(app: &AppHandle) -> Arc<dyn EventSink> {
    Arc::new(TauriSink { app: app.clone() })
}

fn service(state: &State<'_, AppState>) -> Arc<ArgusService> {
    Arc::clone(&state.service)
}

fn map_err(err: argus_core::error::ArgusError) -> String {
    err.to_string()
}

// ------------------------------------------------------------------- status

#[tauri::command]
pub fn status(state: State<'_, AppState>) -> Result<StatusSnapshot, String> {
    service(&state).status().map_err(map_err)
}

#[tauri::command]
pub fn doctor(state: State<'_, AppState>) -> Result<Vec<DoctorCheck>, String> {
    service(&state).doctor().map_err(map_err)
}

// ------------------------------------------------------------------ folders

#[tauri::command]
pub fn list_folders(state: State<'_, AppState>) -> Result<Vec<Folder>, String> {
    service(&state).list_folders().map_err(map_err)
}

#[tauri::command]
pub fn add_folder(
    state: State<'_, AppState>,
    path: String,
    label: Option<String>,
) -> Result<Folder, String> {
    let label = label.unwrap_or_else(|| {
        std::path::Path::new(&path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Folder".into())
    });
    service(&state).add_folder(&path, &label).map_err(map_err)
}

#[tauri::command]
pub fn remove_folder(state: State<'_, AppState>, id: String) -> Result<(), String> {
    service(&state).remove_folder(&id).map_err(map_err)
}

#[tauri::command]
pub fn set_folder_enabled(
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> Result<(), String> {
    service(&state)
        .set_folder_enabled(&id, enabled)
        .map_err(map_err)
}

/// Indexing runs on a worker thread so the window stays responsive.
#[tauri::command]
pub fn index_folder(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<(), String> {
    let service = service(&state);
    let sink = sink(&app);
    std::thread::spawn(move || {
        if let Err(err) = service.index_folder(&id, sink.clone()) {
            sink.emit(&ArgusEvent::Notice {
                level: "error".into(),
                message: err.to_string(),
            });
        }
    });
    Ok(())
}

#[tauri::command]
pub fn index_all(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let service = service(&state);
    let folders = service.list_folders().map_err(map_err)?;
    let sink = sink(&app);
    std::thread::spawn(move || {
        for folder in folders.into_iter().filter(|f| f.enabled) {
            if let Err(err) = service.index_folder(&folder.id, sink.clone()) {
                sink.emit(&ArgusEvent::Notice {
                    level: "error".into(),
                    message: err.to_string(),
                });
            }
        }
    });
    Ok(())
}

#[tauri::command]
pub fn search(
    state: State<'_, AppState>,
    query: String,
    folder_id: Option<String>,
    limit: Option<u32>,
) -> Result<Vec<SearchHit>, String> {
    service(&state)
        .search(&query, folder_id, limit.unwrap_or(20))
        .map_err(map_err)
}

#[tauri::command]
pub fn document_text(state: State<'_, AppState>, id: String) -> Result<String, String> {
    service(&state).document_text(&id).map_err(map_err)
}

/// Reveal a file in the OS file manager. Only paths inside an approved folder
/// may be revealed, so this cannot be used as a generic "open anything" hole.
#[tauri::command]
pub fn reveal_path(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let service = service(&state);
    let canonical = std::fs::canonicalize(&path).map_err(|e| e.to_string())?;
    let allowed = service
        .list_folders()
        .map_err(map_err)?
        .into_iter()
        .filter_map(|f| std::fs::canonicalize(f.path).ok())
        .any(|root| canonical.starts_with(&root));
    if !allowed {
        return Err("That file is outside every approved folder.".into());
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .args(["-R", &canonical.to_string_lossy()])
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        let parent = canonical.parent().unwrap_or(&canonical);
        std::process::Command::new("xdg-open")
            .arg(parent)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ------------------------------------------------------------ conversations

#[tauri::command]
pub fn list_conversations(
    state: State<'_, AppState>,
    project_id: Option<String>,
    limit: Option<u32>,
) -> Result<Vec<Conversation>, String> {
    service(&state)
        .list_conversations(project_id.as_deref(), limit.unwrap_or(50))
        .map_err(map_err)
}

#[tauri::command]
pub fn create_conversation(
    state: State<'_, AppState>,
    project_id: Option<String>,
    title: String,
) -> Result<Conversation, String> {
    service(&state)
        .create_conversation(project_id.as_deref(), &title)
        .map_err(map_err)
}

#[tauri::command]
pub fn conversation_messages(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<Message>, String> {
    service(&state).messages(&id).map_err(map_err)
}

#[tauri::command]
pub fn delete_conversation(state: State<'_, AppState>, id: String) -> Result<(), String> {
    service(&state).delete_conversation(&id).map_err(map_err)
}

#[tauri::command]
pub fn chat_send(
    app: AppHandle,
    state: State<'_, AppState>,
    request: ChatStart,
) -> Result<ChatStartAck, String> {
    service(&state)
        .start_chat(request, sink(&app))
        .map_err(map_err)
}

#[tauri::command]
pub fn chat_cancel(state: State<'_, AppState>, conversation_id: String) -> bool {
    service(&state).cancel_chat(&conversation_id)
}

#[tauri::command]
pub fn preview_context(
    state: State<'_, AppState>,
    query: String,
    project_id: Option<String>,
) -> Result<ContextBundle, String> {
    service(&state)
        .preview_context(&query, project_id.as_deref())
        .map_err(map_err)
}

// ------------------------------------------------------------------- memory

#[tauri::command]
pub fn list_memories(
    state: State<'_, AppState>,
    project_id: Option<String>,
    kind: Option<MemoryKind>,
) -> Result<Vec<Memory>, String> {
    service(&state)
        .list_memories(project_id.as_deref(), kind)
        .map_err(map_err)
}

#[tauri::command]
pub fn create_memory(state: State<'_, AppState>, input: NewMemoryInput) -> Result<Memory, String> {
    service(&state).create_memory(input).map_err(map_err)
}

#[tauri::command]
pub fn update_memory(
    state: State<'_, AppState>,
    id: String,
    title: String,
    body: String,
    confidence: Confidence,
) -> Result<Memory, String> {
    service(&state)
        .update_memory(&id, &title, &body, confidence)
        .map_err(map_err)
}

#[tauri::command]
pub fn delete_memory(state: State<'_, AppState>, id: String) -> Result<(), String> {
    service(&state).delete_memory(&id).map_err(map_err)
}

#[tauri::command]
pub fn export_memories(
    state: State<'_, AppState>,
    project_id: Option<String>,
) -> Result<serde_json::Value, String> {
    service(&state)
        .export_memories(project_id.as_deref())
        .map_err(map_err)
}

#[tauri::command]
pub fn search_memories(state: State<'_, AppState>, query: String) -> Result<Vec<Memory>, String> {
    service(&state).search_memories(&query, 30).map_err(map_err)
}

// ----------------------------------------------------------------- projects

#[tauri::command]
pub fn list_projects(state: State<'_, AppState>) -> Result<Vec<Project>, String> {
    service(&state).list_projects().map_err(map_err)
}

#[tauri::command]
pub fn create_project(
    state: State<'_, AppState>,
    name: String,
    description: String,
) -> Result<Project, String> {
    service(&state)
        .create_project(&name, &description)
        .map_err(map_err)
}

#[tauri::command]
pub fn update_project(
    state: State<'_, AppState>,
    id: String,
    name: String,
    description: String,
) -> Result<(), String> {
    service(&state)
        .update_project(&id, &name, &description)
        .map_err(map_err)
}

#[tauri::command]
pub fn delete_project(state: State<'_, AppState>, id: String) -> Result<(), String> {
    service(&state).delete_project(&id).map_err(map_err)
}

#[tauri::command]
pub fn link_folder(
    state: State<'_, AppState>,
    project_id: String,
    folder_id: String,
) -> Result<(), String> {
    service(&state)
        .link_folder(&project_id, &folder_id)
        .map_err(map_err)
}

#[tauri::command]
pub fn unlink_folder(
    state: State<'_, AppState>,
    project_id: String,
    folder_id: String,
) -> Result<(), String> {
    service(&state)
        .unlink_folder(&project_id, &folder_id)
        .map_err(map_err)
}

// ---------------------------------------------------------------- providers

#[tauri::command]
pub fn list_providers(state: State<'_, AppState>) -> Result<Vec<ProviderInfo>, String> {
    service(&state).list_providers().map_err(map_err)
}

#[tauri::command]
pub fn add_provider(
    state: State<'_, AppState>,
    input: ProviderInput,
) -> Result<ProviderInfo, String> {
    if let Some(url) = input.base_url.as_deref() {
        if input.kind == argus_core::models::ProviderKind::Local && !is_loopback_url(url) {
            return Err("A provider marked local must point at localhost.".into());
        }
    }
    service(&state).add_provider(input).map_err(map_err)
}

#[tauri::command]
pub fn remove_provider(state: State<'_, AppState>, id: String) -> Result<(), String> {
    service(&state).remove_provider(&id).map_err(map_err)
}

#[tauri::command]
pub fn check_provider(state: State<'_, AppState>, id: String) -> Result<ProviderCheck, String> {
    service(&state).check_provider(&id).map_err(map_err)
}

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> Result<ArgusConfig, String> {
    Ok(service(&state).config())
}

#[tauri::command]
pub fn save_config(state: State<'_, AppState>, config: ArgusConfig) -> Result<(), String> {
    service(&state).save_config(&config).map_err(map_err)
}

// ------------------------------------------------------------------- agents

#[tauri::command]
pub fn list_agents(state: State<'_, AppState>) -> Vec<AgentSpec> {
    service(&state).list_agents()
}

#[tauri::command]
pub fn agent_run(
    app: AppHandle,
    state: State<'_, AppState>,
    agent_id: String,
    task: String,
    project_id: Option<String>,
) -> Result<AgentRun, String> {
    service(&state)
        .start_agent_run(&agent_id, &task, project_id.as_deref(), sink(&app))
        .map_err(map_err)
}

#[tauri::command]
pub fn cancel_run(state: State<'_, AppState>, run_id: String) -> bool {
    service(&state).cancel_run(&run_id)
}

#[tauri::command]
pub fn list_runs(state: State<'_, AppState>, limit: Option<u32>) -> Result<Vec<AgentRun>, String> {
    service(&state)
        .list_runs(limit.unwrap_or(20))
        .map_err(map_err)
}

// ----------------------------------------------------------------- activity

#[tauri::command]
pub fn list_activity(
    state: State<'_, AppState>,
    kind: Option<ActivityKind>,
    limit: Option<u32>,
    offset: Option<u32>,
) -> Result<Vec<ActivityRecord>, String> {
    service(&state)
        .list_activity(kind, limit.unwrap_or(100), offset.unwrap_or(0))
        .map_err(map_err)
}

#[tauri::command]
pub fn clear_activity(state: State<'_, AppState>) -> Result<usize, String> {
    service(&state).clear_activity().map_err(map_err)
}

#[tauri::command]
pub fn preview_retention(state: State<'_, AppState>, retention_days: u32) -> Result<usize, String> {
    service(&state)
        .preview_retention(retention_days)
        .map_err(map_err)
}

#[tauri::command]
pub fn apply_retention(state: State<'_, AppState>, retention_days: u32) -> Result<usize, String> {
    service(&state)
        .apply_retention(retention_days)
        .map_err(map_err)
}

#[tauri::command]
pub fn export_activity(state: State<'_, AppState>) -> Result<String, String> {
    service(&state).export_activity(1000).map_err(map_err)
}

// ---------------------------------------------------------------- proposals

#[tauri::command]
pub fn list_proposals(
    state: State<'_, AppState>,
    status: Option<ProposalStatus>,
) -> Result<Vec<WriteProposal>, String> {
    service(&state).list_proposals(status).map_err(map_err)
}

#[tauri::command]
pub fn apply_proposal(state: State<'_, AppState>, id: String) -> Result<(), String> {
    service(&state).apply_proposal(&id).map_err(map_err)
}

#[tauri::command]
pub fn reject_proposal(state: State<'_, AppState>, id: String) -> Result<(), String> {
    service(&state).reject_proposal(&id).map_err(map_err)
}

#[tauri::command]
pub fn request_file_access(
    state: State<'_, AppState>,
    agent_id: String,
    path: String,
) -> Result<Decision, String> {
    service(&state)
        .request_permission(PermissionRequest {
            agent_id,
            capability: argus_core::permissions::Capability::FilesystemRead,
            resource: path,
            reason: "requested from the Agent Hub".into(),
        })
        .map_err(map_err)
}

#[tauri::command]
pub fn agent_read_file(
    state: State<'_, AppState>,
    agent_id: String,
    path: String,
) -> Result<ToolOutcome, String> {
    service(&state)
        .agent_read_file(&agent_id, &path)
        .map_err(map_err)
}

#[tauri::command]
pub fn pending_permissions(state: State<'_, AppState>) -> Vec<(String, PermissionRequest)> {
    service(&state).list_pending_permissions()
}

#[tauri::command]
pub fn resolve_permission(
    state: State<'_, AppState>,
    request_id: String,
    allow: bool,
) -> Result<(), String> {
    service(&state)
        .resolve_permission(&request_id, allow)
        .map_err(map_err)
}
