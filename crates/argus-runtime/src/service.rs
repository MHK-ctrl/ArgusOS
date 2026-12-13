use crate::agents::builtin_agents;
use crate::events::{ArgusEvent, EventSink, NullSink};
use crate::tools::ToolOutcome;
use argus_core::config::ArgusConfig;
use argus_core::error::{ArgusError, Result};
use argus_core::ids::Timestamp;
use argus_core::models::*;
use argus_core::permissions::{Capability, Decision, PermissionRequest};
use argus_indexer::{index_folder, CancelToken};
use argus_providers::{MockProvider, ModelProvider, OpenAiCompatProvider, ProviderRegistry};
use argus_security::broker::BrokerOutcome;
use argus_security::{default_store, PathPolicy, PermissionBroker, SecretStore};
use argus_storage::Db;
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

/// How long an approval stays actionable. Short by design: an approval is for
/// one operation, not a standing grant.
const APPROVAL_TTL_MS: i64 = 10 * 60 * 1000;
/// Grants carrying this note are consumed after a single successful use.
const ONE_SHOT_NOTE: &str = "one-shot approval";

type RunCancelMap = Arc<Mutex<HashMap<String, (String, Arc<AtomicBool>)>>>;

/// A request to start a conversation turn.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatStart {
    pub conversation_id: Option<String>,
    pub project_id: Option<String>,
    #[serde(default)]
    pub provider_id: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    pub message: String,
    #[serde(default = "default_true")]
    pub include_context: bool,
    #[serde(default)]
    pub folder_scope: Option<String>,
    #[serde(default)]
    pub system_prompt: Option<String>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatStartAck {
    pub conversation_id: String,
    pub provider_id: String,
    pub model: String,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusSnapshot {
    pub version: String,
    pub platform: String,
    pub data_dir: String,
    pub database_bytes: u64,
    pub schema_version: i32,
    pub folders: usize,
    pub documents: i64,
    pub text_documents: i64,
    pub chunks: i64,
    pub indexed_bytes: i64,
    pub providers: usize,
    pub routing_policy: RoutingPolicy,
    pub default_provider: Option<String>,
    pub default_model: Option<String>,
    /// Honest platform capability flag: macOS does not expose bubblewrap.
    pub sandbox: String,
    pub agents: usize,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorCheck {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

/// A running index operation the caller can cancel.
pub struct IndexHandle {
    pub folder_id: String,
    pub cancel: CancelToken,
}

/// The shared service. One instance per process; cheap to clone behind `Arc`.
pub struct ArgusService {
    data_dir: PathBuf,
    db: Db,
    config: RwLock<ArgusConfig>,
    registry: RwLock<ProviderRegistry>,
    secrets: Box<dyn SecretStore>,
    cancels: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    run_cancels: RunCancelMap,
}

impl ArgusService {
    pub fn open(data_dir: impl AsRef<Path>) -> Result<Arc<Self>> {
        let data_dir = data_dir.as_ref().to_path_buf();
        let config = ArgusConfig::load_or_create(&data_dir)?;
        let db = Db::open(ArgusConfig::db_path(&data_dir))?;
        let secrets = default_store(&data_dir);
        let registry = ProviderRegistry::new(Vec::new(), config.routing_policy, None, None);
        let service = Arc::new(Self {
            data_dir,
            db,
            config: RwLock::new(config),
            registry: RwLock::new(registry),
            secrets,
            cancels: Arc::new(Mutex::new(HashMap::new())),
            run_cancels: Arc::new(Mutex::new(HashMap::new())),
        });
        service.ensure_builtin_providers()?;
        service.rebuild_registry()?;
        Ok(service)
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn db(&self) -> &Db {
        &self.db
    }

    pub fn config(&self) -> ArgusConfig {
        self.config.read().expect("config lock").clone()
    }

    pub fn save_config(&self, config: &ArgusConfig) -> Result<()> {
        config.save(&self.data_dir)?;
        *self.config.write().expect("config lock") = config.clone();
        self.rebuild_registry()?;
        Ok(())
    }

    // ----------------------------------------------------------------- state

    pub fn status(&self) -> Result<StatusSnapshot> {
        let config = self.config();
        let folders = self.db.list_folders()?;
        let (documents, text_documents, chunks) = self.db.document_counts()?;
        let providers = self.db.list_providers()?;
        Ok(StatusSnapshot {
            version: env!("CARGO_PKG_VERSION").to_string(),
            platform: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
            data_dir: self.data_dir.display().to_string(),
            database_bytes: self.db.size_bytes(),
            schema_version: argus_storage::SCHEMA_VERSION,
            folders: folders.len(),
            documents,
            text_documents,
            chunks,
            indexed_bytes: self.db.total_indexed_bytes()?,
            providers: providers.len(),
            routing_policy: config.routing_policy,
            default_provider: config.default_provider.clone(),
            default_model: config.default_model.clone(),
            sandbox: sandbox_capability(),
            agents: builtin_agents().len(),
        })
    }

    pub fn doctor(&self) -> Result<Vec<DoctorCheck>> {
        let mut checks = Vec::new();
        let config = self.config();
        checks.push(DoctorCheck {
            name: "data directory".into(),
            ok: self.data_dir.is_dir(),
            detail: self.data_dir.display().to_string(),
        });
        checks.push(DoctorCheck {
            name: "database".into(),
            ok: self.db.document_counts().is_ok(),
            detail: format!(
                "schema v{} · {}",
                argus_storage::SCHEMA_VERSION,
                argus_core::ids::Bytes(self.db.size_bytes()).as_human()
            ),
        });
        checks.push(DoctorCheck {
            name: "routing policy".into(),
            ok: true,
            detail: format!("{:?}", config.routing_policy),
        });
        let providers = self.db.list_providers()?;
        checks.push(DoctorCheck {
            name: "providers".into(),
            ok: !providers.is_empty(),
            detail: providers
                .iter()
                .map(|p| p.label.clone())
                .collect::<Vec<_>>()
                .join(", "),
        });
        checks.push(DoctorCheck {
            name: "sandbox".into(),
            ok: true,
            detail: sandbox_capability(),
        });
        checks.push(DoctorCheck {
            name: "secret store".into(),
            ok: self.secrets.is_available(),
            detail: self.secrets.describe(),
        });
        checks.push(DoctorCheck {
            name: "folders".into(),
            ok: true,
            detail: format!("{} approved folder(s)", self.db.list_folders()?.len()),
        });
        Ok(checks)
    }

    // --------------------------------------------------------------- folders

    pub fn add_folder(&self, path: &str, label: &str) -> Result<Folder> {
        let folder = self.db.add_folder(path, label)?;
        self.log_ok(
            ActivityKind::Index,
            "user",
            format!("Approved folder {}", folder.path),
            serde_json::json!({"folderId": folder.id}),
        )?;
        Ok(folder)
    }

    pub fn list_folders(&self) -> Result<Vec<Folder>> {
        self.db.list_folders()
    }

    pub fn remove_folder(&self, id: &str) -> Result<()> {
        self.db.remove_folder(id)?;
        self.log_ok(
            ActivityKind::Index,
            "user",
            "Removed an indexed folder",
            serde_json::json!({"folderId": id}),
        )
    }

    pub fn set_folder_enabled(&self, id: &str, enabled: bool) -> Result<()> {
        self.db.set_folder_enabled(id, enabled)
    }

    pub fn index_folder(&self, id: &str, sink: Arc<dyn EventSink>) -> Result<IndexHandle> {
        let folder = self
            .db
            .list_folders()?
            .into_iter()
            .find(|f| f.id == id)
            .ok_or_else(|| ArgusError::NotFound(format!("folder {id}")))?;
        let cancel = CancelToken::new();
        let started = std::time::Instant::now();
        let report = index_folder(
            &self.db,
            &folder,
            &self.config().indexing,
            &cancel,
            &mut |progress| {
                sink.emit(&ArgusEvent::IndexProgress {
                    folder_id: id.to_string(),
                    scanned: progress.scanned,
                    added: progress.added,
                    skipped: progress.skipped,
                });
            },
        )?;
        sink.emit(&ArgusEvent::IndexFinished {
            folder_id: id.to_string(),
            added: report.added,
            updated: report.updated,
            removed: report.removed,
            skipped: report.skipped,
            duration_ms: report.duration_ms,
        });
        self.log_ok(
            ActivityKind::Index,
            "user",
            format!(
                "Indexed {} ({}+{} docs, {} skipped)",
                folder.label, report.added, report.updated, report.skipped
            ),
            serde_json::json!({
                "folderId": id,
                "scanned": report.scanned,
                "added": report.added,
                "updated": report.updated,
                "removed": report.removed,
                "skipped": report.skipped,
                "durationMs": report.duration_ms,
                "bytesRead": report.bytes_read,
                "elapsedMs": started.elapsed().as_millis(),
            }),
        )?;
        Ok(IndexHandle {
            folder_id: id.to_string(),
            cancel,
        })
    }

    pub fn search(
        &self,
        query: &str,
        folder_id: Option<String>,
        limit: u32,
    ) -> Result<Vec<SearchHit>> {
        let hits = self.db.search(
            query,
            SearchQuery {
                text: query.into(),
                folder_id,
                limit,
            }
            .into(),
        )?;
        // Log the query text but never document contents.
        self.log_ok(
            ActivityKind::Search,
            "user",
            format!(
                "Searched for “{}” ({} hits)",
                truncate(query, 80),
                hits.len()
            ),
            serde_json::json!({"query": truncate(query, 200), "hits": hits.len()}),
        )?;
        Ok(hits)
    }

    pub fn document_text(&self, id: &str) -> Result<String> {
        self.db.document_text(id, 20_000)
    }

    // ----------------------------------------------------------- conversations

    pub fn create_conversation(
        &self,
        project_id: Option<&str>,
        title: &str,
    ) -> Result<Conversation> {
        self.db.create_conversation(project_id, title)
    }

    pub fn list_conversations(
        &self,
        project_id: Option<&str>,
        limit: u32,
    ) -> Result<Vec<Conversation>> {
        self.db.list_conversations(project_id, limit)
    }

    pub fn messages(&self, conversation_id: &str) -> Result<Vec<Message>> {
        self.db.list_messages(conversation_id)
    }

    pub fn delete_conversation(&self, id: &str) -> Result<()> {
        self.db.delete_conversation(id)
    }

    // ----------------------------------------------------------------- memory

    pub fn create_memory(&self, input: NewMemoryInput) -> Result<Memory> {
        let memory = self.db.create_memory(&argus_storage::NewMemory {
            project_id: input.project_id.clone(),
            kind: input.kind,
            title: input.title.clone(),
            body: input.body.clone(),
            provenance: Provenance {
                origin: input.origin.unwrap_or_else(|| "user".into()),
                source_ref: input.source_ref,
                note: input.note,
            },
            confidence: input.confidence.unwrap_or(Confidence::Inferred),
        })?;
        self.log_ok(
            ActivityKind::Memory,
            "user",
            format!("Recorded memory “{}”", memory.title),
            serde_json::json!({"memoryId": memory.id, "kind": format!("{:?}", memory.kind)}),
        )?;
        Ok(memory)
    }

    pub fn list_memories(
        &self,
        project_id: Option<&str>,
        kind: Option<MemoryKind>,
    ) -> Result<Vec<Memory>> {
        self.db.list_memories(project_id, kind)
    }

    pub fn update_memory(
        &self,
        id: &str,
        title: &str,
        body: &str,
        confidence: Confidence,
    ) -> Result<Memory> {
        self.db.update_memory(id, title, body, confidence)
    }

    pub fn delete_memory(&self, id: &str) -> Result<()> {
        self.db.delete_memory(id)?;
        self.log_ok(
            ActivityKind::Memory,
            "user",
            "Deleted a memory",
            serde_json::json!({"memoryId": id}),
        )
    }

    pub fn export_memories(&self, project_id: Option<&str>) -> Result<serde_json::Value> {
        self.db.export_memories(project_id)
    }

    pub fn search_memories(&self, query: &str, limit: u32) -> Result<Vec<Memory>> {
        self.db.search_memories(query, limit)
    }

    // --------------------------------------------------------------- projects

    pub fn create_project(&self, name: &str, description: &str) -> Result<Project> {
        let project = self.db.create_project(name, description)?;
        self.log_ok(
            ActivityKind::Project,
            "user",
            format!("Created project {}", project.name),
            serde_json::json!({"projectId": project.id}),
        )?;
        Ok(project)
    }

    pub fn list_projects(&self) -> Result<Vec<Project>> {
        self.db.list_projects()
    }

    pub fn update_project(&self, id: &str, name: &str, description: &str) -> Result<()> {
        self.db.update_project(id, name, description)
    }

    pub fn delete_project(&self, id: &str) -> Result<()> {
        self.db.delete_project(id)
    }

    pub fn link_folder(&self, project_id: &str, folder_id: &str) -> Result<()> {
        self.db.link_folder(project_id, folder_id)
    }

    pub fn unlink_folder(&self, project_id: &str, folder_id: &str) -> Result<()> {
        self.db.unlink_folder(project_id, folder_id)
    }

    // -------------------------------------------------------------- providers

    fn ensure_builtin_providers(&self) -> Result<()> {
        if self.db.list_providers()?.is_empty() {
            self.db.upsert_provider(&MockProvider::new().info())?;
        }
        Ok(())
    }

    pub fn add_provider(&self, input: ProviderInput) -> Result<ProviderInfo> {
        let id = input.id.unwrap_or_else(|| slug(&input.label));
        if id.is_empty() {
            return Err(ArgusError::Invalid("provider id is required".into()));
        }
        let base_url = input
            .base_url
            .map(|u| u.trim().trim_end_matches('/').to_string());
        if input.kind != ProviderKind::Mock && base_url.is_none() {
            return Err(ArgusError::Invalid(
                "a base URL is required for this provider".into(),
            ));
        }
        if let Some(url) = &base_url {
            if !(url.starts_with("http://") || url.starts_with("https://")) {
                return Err(ArgusError::Invalid(
                    "base URL must start with http:// or https://".into(),
                ));
            }
        }
        let is_local = argus_providers::looks_like_local_kind(input.kind, base_url.as_deref());
        let info = ProviderInfo {
            id: id.clone(),
            label: input.label.trim().to_string(),
            kind: input.kind,
            base_url,
            models: input.models.clone(),
            default_model: input.models.first().cloned(),
            has_credential: false,
            is_local,
            enabled: true,
            last_check: None,
        };
        if let Some(key) = input.api_key.as_deref().filter(|k| !k.trim().is_empty()) {
            self.secrets.set(&format!("provider:{id}"), key.trim())?;
        }
        self.db.upsert_provider(&info)?;
        self.rebuild_registry()?;
        self.log_ok(
            ActivityKind::System,
            "user",
            format!("Configured provider {}", info.label),
            serde_json::json!({"providerId": info.id, "local": info.is_local, "kind": format!("{:?}", info.kind)}),
        )?;
        Ok(self
            .db
            .get_provider(&info.id)?
            .expect("provider just written"))
    }

    pub fn list_providers(&self) -> Result<Vec<ProviderInfo>> {
        let mut providers = self.db.list_providers()?;
        for provider in providers.iter_mut() {
            // The mock provider has no credential; querying the OS keychain for
            // it only adds latency (and a needless Keychain miss per call).
            provider.has_credential = if provider.kind == ProviderKind::Mock {
                false
            } else {
                self.secrets
                    .get(&format!("provider:{}", provider.id))
                    .ok()
                    .flatten()
                    .is_some()
            };
            provider.last_check = None;
        }
        Ok(providers)
    }

    pub fn remove_provider(&self, id: &str) -> Result<()> {
        if id == "mock" {
            return Err(ArgusError::Invalid(
                "the offline mock provider is required for diagnostics".into(),
            ));
        }
        let _ = self.secrets.delete(&format!("provider:{id}"));
        self.db.delete_provider(id)?;
        self.rebuild_registry()?;
        self.log_ok(
            ActivityKind::System,
            "system",
            "Removed a provider",
            serde_json::json!({"providerId": id}),
        )
    }

    pub fn check_provider(&self, id: &str) -> Result<ProviderCheck> {
        let provider = self
            .registry
            .read()
            .expect("registry lock")
            .provider(id)
            .ok_or_else(|| ArgusError::NotFound(format!("provider {id}")))?;
        let check = match provider.check() {
            Ok(check) => check,
            Err(err) => ProviderCheck {
                at: Timestamp::now(),
                ok: false,
                message: err.to_string(),
                latency_ms: None,
            },
        };
        self.log_activity(
            ActivityKind::System,
            "system",
            format!("Checked provider {id}"),
            serde_json::json!({"providerId": id, "ok": check.ok, "message": check.message}),
            if check.ok {
                ActivityStatus::Ok
            } else {
                ActivityStatus::Failed
            },
            false,
        )?;
        Ok(check)
    }

    fn rebuild_registry(&self) -> Result<()> {
        let config = self.config();
        let infos = self.db.list_providers()?;
        let mut entries: Vec<(ProviderInfo, Arc<dyn ModelProvider>)> = Vec::new();
        for mut info in infos {
            if !info.enabled {
                continue;
            }
            let provider: Arc<dyn ModelProvider> = match info.kind {
                ProviderKind::Mock => Arc::new(MockProvider::new()),
                _ => {
                    let key = self
                        .secrets
                        .get(&format!("provider:{}", info.id))
                        .ok()
                        .flatten();
                    info.has_credential = key.is_some();
                    match OpenAiCompatProvider::new(info.clone(), key) {
                        Ok(provider) => Arc::new(provider),
                        Err(_) => continue,
                    }
                }
            };
            entries.push((info, provider));
        }
        let registry = ProviderRegistry::new(
            entries,
            config.routing_policy,
            config.default_provider.clone(),
            config.default_model.clone(),
        );
        *self.registry.write().expect("registry lock") = registry;
        Ok(())
    }

    pub(crate) fn registry_provider(
        &self,
        id: &str,
    ) -> Option<Arc<dyn argus_providers::ModelProvider>> {
        let registry = self.registry.read().expect("registry lock");
        registry.provider(id)
    }

    pub fn registry_snapshot(&self) -> (RoutingPolicy, Vec<ProviderInfo>) {
        let registry = self.registry.read().expect("registry lock");
        (registry.policy(), registry.infos())
    }

    // ------------------------------------------------------------------- chat

    /// Start a chat turn. Returns as soon as the turn is queued; deltas arrive
    /// on `sink` from a background thread.
    pub fn start_chat(
        self: &Arc<Self>,
        request: ChatStart,
        sink: Arc<dyn EventSink>,
    ) -> Result<ChatStartAck> {
        let message = request.message.trim().to_string();
        if message.is_empty() {
            return Err(ArgusError::Invalid("message is empty".into()));
        }
        let conversation = match &request.conversation_id {
            Some(id) => self
                .db
                .get_conversation(id)?
                .ok_or_else(|| ArgusError::NotFound(format!("conversation {id}")))?,
            None => self
                .db
                .create_conversation(request.project_id.as_deref(), &title_from(&message))?,
        };
        let route = {
            let registry = self.registry.read().expect("registry lock");
            registry
                .resolve(request.provider_id.as_deref(), request.model.as_deref())
                .map_err(|e| ArgusError::Provider(e.to_string()))?
        };
        let ack = ChatStartAck {
            conversation_id: conversation.id.clone(),
            provider_id: route.provider_id.clone(),
            model: route.model.clone(),
        };
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancels
            .lock()
            .expect("cancel lock")
            .insert(conversation.id.clone(), Arc::clone(&cancel));
        let service = Arc::clone(self);
        std::thread::spawn(move || {
            service.run_chat_turn(conversation.id, message, request, route, sink, cancel);
        });
        Ok(ack)
    }

    /// Blocking variant used by the CLI and tests. Returns the assistant text.
    pub fn chat_blocking(&self, request: ChatStart) -> Result<String> {
        let message = request.message.trim().to_string();
        if message.is_empty() {
            return Err(ArgusError::Invalid("message is empty".into()));
        }
        let conversation = match &request.conversation_id {
            Some(id) => self
                .db
                .get_conversation(id)?
                .ok_or_else(|| ArgusError::NotFound(format!("conversation {id}")))?,
            None => self
                .db
                .create_conversation(request.project_id.as_deref(), &title_from(&message))?,
        };
        let route = {
            let registry = self.registry.read().expect("registry lock");
            registry
                .resolve(request.provider_id.as_deref(), request.model.as_deref())
                .map_err(|e| ArgusError::Provider(e.to_string()))?
        };
        let cancel = Arc::new(AtomicBool::new(false));
        self.run_chat_turn(
            conversation.id,
            message,
            request,
            route,
            Arc::new(NullSink),
            cancel,
        )
        .ok_or_else(|| ArgusError::Provider("chat turn failed".into()))
    }

    /// RAII cleanup for a cancellation slot: when the turn/runs ends, the entry
    /// is removed, so the maps stay bounded by the number of live operations.
    pub(crate) fn cancel_slot(&self, conversation_id: &str) -> CancelSlot {
        CancelSlot {
            map: Arc::clone(&self.cancels),
            key: conversation_id.to_string(),
        }
    }

    /// Cancel an agent run. Idempotent; invalidates approvals requested by that
    /// agent so a cancelled run cannot be completed by a stale approval.
    pub fn cancel_run(&self, run_id: &str) -> bool {
        let entry = self
            .run_cancels
            .lock()
            .expect("run cancel lock")
            .get(run_id)
            .cloned();
        match entry {
            Some((agent_id, flag)) => {
                flag.store(true, Ordering::SeqCst);
                self.invalidate_pending_for_agent(&agent_id);
                true
            }
            None => false,
        }
    }

    #[cfg(test)]
    pub(crate) fn debug_active_chats(&self) -> usize {
        self.cancels.lock().map(|map| map.len()).unwrap_or(0)
    }

    #[cfg(test)]
    pub(crate) fn debug_active_runs(&self) -> usize {
        self.run_cancels.lock().map(|map| map.len()).unwrap_or(0)
    }

    pub fn cancel_chat(&self, conversation_id: &str) -> bool {
        let mut cancels = self.cancels.lock().expect("cancel lock");
        if let Some(flag) = cancels.get_mut(conversation_id) {
            flag.store(true, Ordering::SeqCst);
            true
        } else {
            false
        }
    }

    /// Build the exact context bundle a chat turn would use, so the UI can show
    /// "what the model will see" before sending anything.
    pub fn preview_context(
        &self,
        query: &str,
        project_id: Option<&str>,
    ) -> Result<crate::context::ContextBundle> {
        crate::context::build_context(&self.db, query, project_id, None)
    }

    // ---------------------------------------------------------------- agents

    pub fn list_agents(&self) -> Vec<AgentSpec> {
        builtin_agents()
    }

    /// Start an agent run on a worker thread. Returns the persisted run record
    /// immediately; progress arrives as `AgentRunChanged` and `ChatDelta`
    /// events, and `cancel_run` stops it.
    pub fn start_agent_run(
        self: &Arc<Self>,
        agent_id: &str,
        task: &str,
        project_id: Option<&str>,
        sink: Arc<dyn EventSink>,
    ) -> Result<AgentRun> {
        let agent = crate::agents::find_agent(agent_id)
            .ok_or_else(|| ArgusError::NotFound(format!("agent {agent_id}")))?;
        let run = self.db.create_run(agent.id.as_str(), task)?;
        let cancel = Arc::new(AtomicBool::new(false));
        self.run_cancels
            .lock()
            .expect("run cancel lock")
            .insert(run.id.clone(), (agent.id.clone(), Arc::clone(&cancel)));
        let service = Arc::clone(self);
        let thread_run = run.clone();
        let project = project_id.map(str::to_string);
        let task_owned = task.to_string();
        std::thread::spawn(move || {
            service.execute_agent_run(thread_run, agent, task_owned, project, sink, cancel);
        });
        Ok(run)
    }

    /// Blocking run used by the CLI and tests.
    pub fn run_agent(
        &self,
        agent_id: &str,
        task: &str,
        project_id: Option<&str>,
        sink: Arc<dyn EventSink>,
    ) -> Result<AgentRun> {
        let agent = crate::agents::find_agent(agent_id)
            .ok_or_else(|| ArgusError::NotFound(format!("agent {agent_id}")))?;
        let run = self.db.create_run(agent.id.as_str(), task)?;
        let cancel = Arc::new(AtomicBool::new(false));
        self.run_cancels
            .lock()
            .expect("run cancel lock")
            .insert(run.id.clone(), (agent.id.clone(), Arc::clone(&cancel)));
        Ok(self.execute_agent_run(
            run,
            agent,
            task.to_string(),
            project_id.map(str::to_string),
            sink,
            cancel,
        ))
    }

    pub(crate) fn execute_agent_run(
        &self,
        run: AgentRun,
        agent: AgentSpec,
        task: String,
        project_id: Option<String>,
        sink: Arc<dyn EventSink>,
        cancel: Arc<AtomicBool>,
    ) -> AgentRun {
        // Remove the cancellation entry regardless of how the run ends.
        let _slot = RunCancelSlot {
            map: Arc::clone(&self.run_cancels),
            key: run.id.clone(),
        };

        if cancel.load(Ordering::SeqCst) {
            let _ = self.log_activity(
                ActivityKind::Agent,
                format!("agent:{}", agent.id),
                format!("{} was cancelled before it started", agent.name),
                serde_json::json!({"agentId": agent.id, "runId": run.id}),
                ActivityStatus::Cancelled,
                false,
            );
            return finalize_run(
                self.db(),
                sink.as_ref(),
                run,
                RunStatus::Cancelled,
                None,
                Some("cancelled by user".into()),
            );
        }

        sink.emit(&ArgusEvent::AgentRunChanged {
            run_id: run.id.clone(),
            status: "running".into(),
        });

        let context =
            match crate::context::build_context(&self.db, &task, project_id.as_deref(), None) {
                Ok(context) => context,
                Err(err) => {
                    return finalize_run(
                        self.db(),
                        sink.as_ref(),
                        run,
                        RunStatus::Failed,
                        None,
                        Some(err.to_string()),
                    );
                }
            };
        if cancel.load(Ordering::SeqCst) {
            return finalize_run(
                self.db(),
                sink.as_ref(),
                run,
                RunStatus::Cancelled,
                None,
                Some("cancelled by user".into()),
            );
        }

        let messages = vec![
            argus_providers::ChatMessage {
                role: "system".into(),
                content: agent.system_prompt.clone(),
            },
            argus_providers::ChatMessage {
                role: "user".into(),
                content: format!("{task}\n\n<context>\n{}\n</context>", context.prompt),
            },
        ];
        let route = {
            let registry = self.registry.read().expect("registry lock");
            match registry.resolve(None, None) {
                Ok(route) => route,
                Err(err) => {
                    return finalize_run(
                        self.db(),
                        sink.as_ref(),
                        run,
                        RunStatus::Failed,
                        None,
                        Some(err.to_string()),
                    );
                }
            }
        };
        let provider = match self.registry_provider(&route.provider_id) {
            Some(provider) => provider,
            None => {
                return finalize_run(
                    self.db(),
                    sink.as_ref(),
                    run,
                    RunStatus::Failed,
                    None,
                    Some("provider disappeared".into()),
                )
            }
        };

        let mut output = String::new();
        let mut provider_request = argus_providers::ChatRequest::new(route.model.clone(), messages);
        provider_request.max_tokens = 900;
        let cancelled_during_stream = Arc::new(AtomicBool::new(false));
        let stream_cancel = Arc::clone(&cancelled_during_stream);
        let stream_flag = Arc::clone(&cancel);
        let result = provider.stream(&provider_request, &mut |delta| {
            if stream_flag.load(Ordering::SeqCst) {
                stream_cancel.store(true, Ordering::SeqCst);
                return false;
            }
            output.push_str(delta);
            sink.emit(&ArgusEvent::ChatDelta {
                conversation_id: run.id.clone(),
                delta: delta.to_string(),
            });
            true
        });

        if cancelled_during_stream.load(Ordering::SeqCst) || cancel.load(Ordering::SeqCst) {
            let _ = self.log_activity(
                ActivityKind::Agent,
                format!("agent:{}", agent.id),
                format!("{} was cancelled", agent.name),
                serde_json::json!({
                    "agentId": agent.id,
                    "runId": run.id,
                    "partialBytes": output.len(),
                }),
                ActivityStatus::Cancelled,
                false,
            );
            return finalize_run(
                self.db(),
                sink.as_ref(),
                run,
                RunStatus::Cancelled,
                None,
                Some("cancelled by user".into()),
            );
        }

        match result {
            Ok(usage) => {
                let _ = self.log_ok(
                    ActivityKind::Agent,
                    format!("agent:{}", agent.id),
                    format!("{} completed a task", agent.name),
                    serde_json::json!({
                        "agentId": agent.id,
                        "runId": run.id,
                        "sources": context.refs.len(),
                        "promptTokens": usage.prompt_tokens,
                        "completionTokens": usage.completion_tokens,
                    }),
                );
                finalize_run(
                    self.db(),
                    sink.as_ref(),
                    run,
                    RunStatus::Completed,
                    Some(output),
                    None,
                )
            }
            Err(err) => {
                let text = err.to_string();
                let _ = self.log_activity(
                    ActivityKind::Agent,
                    format!("agent:{}", agent.id),
                    format!("{} failed", agent.name),
                    serde_json::json!({"agentId": agent.id, "runId": run.id, "error": text}),
                    ActivityStatus::Failed,
                    false,
                );
                finalize_run(
                    self.db(),
                    sink.as_ref(),
                    run,
                    RunStatus::Failed,
                    None,
                    Some(text),
                )
            }
        }
    }

    pub fn list_runs(&self, limit: u32) -> Result<Vec<AgentRun>> {
        self.db.list_runs(limit)
    }

    // -------------------------------------------------------------- approvals

    /// Ask the broker for a decision about an agent action.
    ///
    /// Single source of truth: the same `PermissionBroker` used by tests and by
    /// the CLI. The model is never consulted here.
    pub fn request_permission(&self, request: PermissionRequest) -> Result<Decision> {
        let now = argus_core::ids::now_ms();
        // Opportunistic cleanup: expired grants and abandoned approvals must
        // never accumulate or remain usable.
        let _ = self.db.delete_expired_grants(now);
        let _ = self.db.delete_expired_approvals(now);

        let policy = self.policy_for(&request.agent_id)?;
        let broker = PermissionBroker::new(policy);
        let grants = self.db.list_grants(&request.agent_id)?;

        let decision = match broker.evaluate(&request, &grants) {
            BrokerOutcome::Allowed { rule } => Decision::Allow { rule },
            BrokerOutcome::Denied { reason } => Decision::Deny { reason },
            BrokerOutcome::NeedsApproval { reason } => {
                let id = self
                    .db
                    .create_approval(&request, now, now + APPROVAL_TTL_MS)?;
                Decision::NeedsApproval {
                    reason,
                    request_id: id,
                }
            }
        };

        let status = match &decision {
            Decision::Allow { .. } => ActivityStatus::Ok,
            Decision::NeedsApproval { .. } => ActivityStatus::Pending,
            Decision::Deny { .. } => ActivityStatus::Denied,
        };
        self.log_activity(
            ActivityKind::Permission,
            format!("agent:{}", request.agent_id),
            format!("{} request for {}", request.capability, request.resource),
            serde_json::json!({"decision": decision, "capability": request.capability.as_str(), "resource": request.resource}),
            status,
            false,
        )?;
        Ok(decision)
    }

    /// User answered an approval prompt.
    pub fn resolve_permission(&self, request_id: &str, allow: bool) -> Result<()> {
        let now = argus_core::ids::now_ms();
        let approval = self
            .db
            .take_approval(request_id)?
            .ok_or_else(|| ArgusError::NotFound(format!("approval {request_id}")))?;
        if approval.expires_at <= now {
            return Err(ArgusError::Invalid(
                "this approval request expired; ask the agent to request access again".into(),
            ));
        }
        let request = approval.request;
        if allow {
            // One operation, ten minutes, exact resource. No standing access.
            self.db.add_grant(
                &request.agent_id,
                request.capability,
                &request.resource,
                ONE_SHOT_NOTE,
                Some(now + APPROVAL_TTL_MS),
            )?;
        }
        self.log_activity(
            ActivityKind::Permission,
            "user",
            format!(
                "{} {} for {}",
                if allow { "Approved" } else { "Denied" },
                request.capability,
                request.resource
            ),
            serde_json::json!({
                "requestId": request_id,
                "allowed": allow,
                "oneShot": true,
                "expiresInMs": APPROVAL_TTL_MS,
            }),
            if allow {
                ActivityStatus::Ok
            } else {
                ActivityStatus::Denied
            },
            false,
        )
    }

    /// Invalidate every outstanding approval for one agent (used on cancel).
    pub(crate) fn invalidate_pending_for_agent(&self, agent_id: &str) {
        let _ = self.db.delete_approvals_for_agent(agent_id);
    }

    pub fn list_pending_permissions(&self) -> Vec<(String, PermissionRequest)> {
        let now = argus_core::ids::now_ms();
        let _ = self.db.delete_expired_approvals(now);
        self.db
            .list_approvals(now)
            .unwrap_or_default()
            .into_iter()
            .map(|approval| (approval.id, approval.request))
            .collect()
    }

    /// Agent file read, enforced by the broker.
    /// Read a file on behalf of an agent, with the broker as the authority.
    ///
    /// * outside every approved folder, or a protected filename → denied;
    /// * inside a folder without a grant → denied with “approval required”
    ///   (the caller can request an approval id and show the dialog);
    /// * with a valid grant → the file is opened and its descriptor identity is
    ///   re-verified; a one-shot approval is consumed by the successful read.
    pub fn agent_read_file(&self, agent_id: &str, path: &str) -> Result<ToolOutcome> {
        let now = argus_core::ids::now_ms();
        let _ = self.db.delete_expired_grants(now);

        let policy = self.policy_for(agent_id)?;
        let broker = PermissionBroker::new(policy);
        let grants = self.db.list_grants(agent_id)?;
        let request = PermissionRequest {
            agent_id: agent_id.to_string(),
            capability: Capability::FilesystemRead,
            resource: path.to_string(),
            reason: "agent file read".into(),
        };

        let (outcome, consumed_grant) = match broker.evaluate(&request, &grants) {
            BrokerOutcome::Denied { reason } => (ToolOutcome::Denied { reason }, false),
            BrokerOutcome::NeedsApproval { reason } => (
                ToolOutcome::Denied {
                    reason: format!("{reason} — approve this operation in the Agent Hub first"),
                },
                false,
            ),
            BrokerOutcome::Allowed { .. } => {
                let outcome = crate::tools::read_text_file(broker.policy(), Path::new(path));
                let consumed = if matches!(outcome, ToolOutcome::Allowed { .. }) {
                    self.db.consume_one_shot_grants(
                        agent_id,
                        Capability::FilesystemRead,
                        path,
                        ONE_SHOT_NOTE,
                    )? > 0
                } else {
                    false
                };
                (outcome, consumed)
            }
        };

        let (status, detail) = match &outcome {
            ToolOutcome::Allowed { bytes, .. } => (
                ActivityStatus::Ok,
                serde_json::json!({"bytes": bytes, "oneShotConsumed": consumed_grant}),
            ),
            ToolOutcome::Denied { reason } => (
                ActivityStatus::Denied,
                serde_json::json!({"reason": reason}),
            ),
        };
        self.log_activity(
            ActivityKind::Permission,
            format!("agent:{agent_id}"),
            format!("Read request for {path}"),
            serde_json::json!({"path": path, "detail": detail}),
            status,
            false,
        )?;
        Ok(outcome)
    }

    /// Create a reviewable write proposal. Nothing is written here.
    pub fn propose_write(
        &self,
        agent_id: &str,
        path: &str,
        content: &str,
    ) -> Result<WriteProposal> {
        let policy = self.policy_for(agent_id)?;
        policy
            .resolve(Path::new(path), Capability::FilesystemWrite)
            .map_err(|e| ArgusError::Denied(e.to_string()))?;
        let before = std::fs::read_to_string(path).unwrap_or_default();
        let proposal = self.db.create_proposal(None, path, &before, content)?;
        self.log_activity(
            ActivityKind::Agent,
            format!("agent:{agent_id}"),
            format!("Proposed an edit to {path}"),
            serde_json::json!({"proposalId": proposal.id, "path": path, "beforeBytes": before.len(), "afterBytes": content.len()}),
            ActivityStatus::Pending,
            false,
        )?;
        Ok(proposal)
    }

    pub fn list_proposals(&self, status: Option<ProposalStatus>) -> Result<Vec<WriteProposal>> {
        self.db.list_proposals(status)
    }

    /// Apply an approved proposal.
    ///
    /// Hardened in v0.2:
    /// * the path is re-resolved against the *current* policy (a folder may have
    ///   been unapproved since the proposal was created);
    /// * the target must not be a symlink, and its current content must still
    ///   equal what the proposal recorded (`before`) — otherwise the file changed
    ///   underneath the review and the proposal is rejected;
    /// * the new content is written to a `create_new` temporary file in the same
    ///   directory, so a pre-created symlink at the temp path cannot redirect the
    ///   write, then atomically renamed over the target.
    pub fn apply_proposal(&self, id: &str) -> Result<()> {
        let proposal = self
            .db
            .get_proposal(id)?
            .ok_or_else(|| ArgusError::NotFound(format!("proposal {id}")))?;
        if proposal.status != ProposalStatus::Pending {
            return Err(ArgusError::Invalid(
                "this proposal has already been resolved".into(),
            ));
        }
        let path = PathBuf::from(&proposal.path);
        self.policy_for("user")?
            .resolve(&path, Capability::FilesystemWrite)
            .map_err(|e| ArgusError::Denied(e.to_string()))?;

        if let Ok(meta) = std::fs::symlink_metadata(&path) {
            if meta.file_type().is_symlink() {
                return Err(ArgusError::Denied(
                    "the target is a symlink; proposals cannot replace links".into(),
                ));
            }
        }

        let current = match std::fs::read_to_string(&path) {
            Ok(text) => Some(text),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
            Err(err) => return Err(ArgusError::Io(err.to_string())),
        };
        let unchanged = match &current {
            Some(text) => *text == proposal.before,
            None => proposal.before.is_empty(),
        };
        if !unchanged {
            return Err(ArgusError::Invalid(
                "the file changed after this proposal was created; reject it and create a new proposal"
                    .into(),
            ));
        }

        let parent = path
            .parent()
            .ok_or_else(|| ArgusError::Invalid("proposal path has no parent".into()))?;
        let name = path
            .file_name()
            .ok_or_else(|| ArgusError::Invalid("proposal path has no file name".into()))?
            .to_string_lossy()
            .to_string();
        let tmp = parent.join(format!(".{name}.argus-tmp-{id}"));

        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|err| {
                ArgusError::Invalid(format!(
                    "could not create a safe temporary file ({}); reject this proposal if a file already exists at its temporary path",
                    err.kind()
                ))
            })?;
        let write_result = file
            .write_all(proposal.after.as_bytes())
            .and_then(|_| file.sync_all());
        drop(file);
        if let Err(err) = write_result {
            let _ = std::fs::remove_file(&tmp);
            return Err(ArgusError::Io(err.to_string()));
        }
        if let Err(err) = std::fs::rename(&tmp, &path) {
            let _ = std::fs::remove_file(&tmp);
            return Err(ArgusError::Io(err.to_string()));
        }

        self.db.set_proposal_status(id, ProposalStatus::Applied)?;
        self.log_ok(
            ActivityKind::Agent,
            "user",
            format!("Applied edit to {}", proposal.path),
            serde_json::json!({"proposalId": id, "path": proposal.path, "bytes": proposal.after.len()}),
        )
    }

    pub fn reject_proposal(&self, id: &str) -> Result<()> {
        self.db.set_proposal_status(id, ProposalStatus::Rejected)?;
        self.log_ok(
            ActivityKind::Agent,
            "user",
            "Rejected a proposed edit",
            serde_json::json!({"proposalId": id}),
        )
    }

    /// The approved folders define the hard boundary. Grants are **not** added
    /// as roots: an approval narrows a request inside an approved folder, it
    /// never widens the folder boundary itself.
    fn policy_for(&self, _agent_id: &str) -> Result<PathPolicy> {
        let roots: Vec<PathBuf> = self
            .db
            .list_folders()?
            .into_iter()
            .filter(|folder| folder.enabled)
            .map(|folder| PathBuf::from(folder.path))
            .collect();
        PathPolicy::new(roots)
    }

    // -------------------------------------------------------------- activity

    pub fn list_activity(
        &self,
        kind: Option<ActivityKind>,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<ActivityRecord>> {
        self.db.list_activity(kind, limit, offset)
    }

    pub fn clear_activity(&self) -> Result<usize> {
        self.db.clear_activity()
    }

    // -------------------------------------------------------------- retention

    /// How many conversations would a cleanup remove? Read-only.
    pub fn preview_retention(&self, retention_days: u32) -> Result<usize> {
        if retention_days == 0 {
            return Err(ArgusError::Invalid(
                "retention must be at least one day".into(),
            ));
        }
        self.db.count_prunable_conversations(retention_days)
    }

    /// Delete conversations older than the window. Only conversations and their
    /// messages are affected; documents, folders and memories are never
    /// touched. The UI calls this only after a preview and explicit
    /// confirmation.
    pub fn apply_retention(&self, retention_days: u32) -> Result<usize> {
        if retention_days == 0 {
            return Err(ArgusError::Invalid(
                "retention must be at least one day".into(),
            ));
        }
        let removed = self.db.prune_conversations(retention_days)?;
        self.log_ok(
            ActivityKind::System,
            "user",
            format!("Deleted {removed} conversation(s) older than {retention_days} days"),
            serde_json::json!({
                "retentionDays": retention_days,
                "removed": removed,
                "scope": "conversations+messages only",
            }),
        )?;
        Ok(removed)
    }

    pub fn export_activity(&self, limit: u32) -> Result<String> {
        self.db.export_activity(limit)
    }

    pub fn log_ok(
        &self,
        kind: ActivityKind,
        actor: impl Into<String>,
        summary: impl Into<String>,
        detail: serde_json::Value,
    ) -> Result<()> {
        self.log_activity(kind, actor, summary, detail, ActivityStatus::Ok, false)
    }

    pub(crate) fn log_activity_failed(
        &self,
        kind: ActivityKind,
        actor: impl Into<String>,
        summary: impl Into<String>,
        detail: serde_json::Value,
    ) -> Result<()> {
        self.log_activity(kind, actor, summary, detail, ActivityStatus::Failed, false)
    }

    fn log_activity(
        &self,
        kind: ActivityKind,
        actor: impl Into<String>,
        summary: impl Into<String>,
        detail: serde_json::Value,
        status: ActivityStatus,
        redacted: bool,
    ) -> Result<()> {
        let (detail, was_redacted) = argus_security::redact_json(&detail);
        self.db.record_activity(&argus_storage::NewActivity {
            kind,
            actor: actor.into(),
            summary: summary.into(),
            detail,
            status,
            redacted: redacted || was_redacted,
        })?;
        Ok(())
    }
}

/// Input for creating a memory from the UI/CLI.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewMemoryInput {
    #[serde(default)]
    pub project_id: Option<String>,
    pub kind: MemoryKind,
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub confidence: Option<Confidence>,
    #[serde(default)]
    pub source_ref: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub origin: Option<String>,
}

/// Input for adding a provider.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInput {
    #[serde(default)]
    pub id: Option<String>,
    pub label: String,
    pub kind: ProviderKind,
    #[serde(default)]
    pub base_url: Option<String>,
    #[serde(default)]
    pub models: Vec<String>,
    /// Never logged, never persisted in SQLite.
    #[serde(default)]
    pub api_key: Option<String>,
}

fn title_from(message: &str) -> String {
    let first_line = message.lines().next().unwrap_or(message);
    truncate(first_line.trim(), 64)
}

fn truncate(input: &str, max: usize) -> String {
    if input.chars().count() <= max {
        return input.to_string();
    }
    let mut out: String = input.chars().take(max).collect();
    out.push('…');
    out
}

fn slug(label: &str) -> String {
    label
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

/// What this build can actually enforce on the current platform.
pub fn sandbox_capability() -> String {
    #[cfg(target_os = "linux")]
    {
        if which("bwrap") {
            "linux: bubblewrap detected; agent sandbox adapter available".into()
        } else {
            "linux: bubblewrap not installed; application-level policy only".into()
        }
    }
    #[cfg(target_os = "macos")]
    {
        "macos: application-level path enforcement only (no OS sandbox in this build)".into()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        "unsupported platform: application-level policy only".into()
    }
}

#[cfg(target_os = "linux")]
fn which(binary: &str) -> bool {
    std::env::var_os("PATH")
        .map(|paths| {
            std::env::split_paths(&paths).any(|dir| {
                let candidate = dir.join(binary);
                candidate.is_file()
            })
        })
        .unwrap_or(false)
}

/// Removes a chat cancellation flag when the turn ends.
pub(crate) struct CancelSlot {
    map: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    key: String,
}

impl Drop for CancelSlot {
    fn drop(&mut self) {
        if let Ok(mut map) = self.map.lock() {
            map.remove(&self.key);
        }
    }
}

/// Removes an agent-run cancellation entry when the run ends.
struct RunCancelSlot {
    map: RunCancelMap,
    key: String,
}

impl Drop for RunCancelSlot {
    fn drop(&mut self) {
        if let Ok(mut map) = self.map.lock() {
            map.remove(&self.key);
        }
    }
}

/// Persist the final state of an agent run and emit the change event.
fn finalize_run(
    db: &Db,
    sink: &dyn EventSink,
    mut run: AgentRun,
    status: RunStatus,
    result: Option<String>,
    error: Option<String>,
) -> AgentRun {
    let _ = db.finish_run(&run.id, status, result.as_deref(), error.as_deref());
    run.status = status;
    run.finished_at = Some(Timestamp::now());
    run.result = result;
    run.error = error;
    sink.emit(&ArgusEvent::AgentRunChanged {
        run_id: run.id.clone(),
        status: format!("{status:?}").to_lowercase(),
    });
    run
}
