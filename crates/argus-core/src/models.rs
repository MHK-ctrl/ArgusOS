//! Domain models shared by every ArgusOS component.

use crate::ids::Timestamp;
use serde::{Deserialize, Serialize};

/// A user-approved directory that may be indexed.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub id: String,
    pub path: String,
    pub label: String,
    pub enabled: bool,
    pub created_at: Timestamp,
    pub last_indexed_at: Option<Timestamp>,
    pub document_count: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DocKind {
    /// Content was extracted and is full-text searchable.
    Text,
    /// Metadata-only (binary office formats, images, archives). Searchable by
    /// name/path. Never presented as if its content had been read.
    Metadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    pub id: String,
    pub folder_id: String,
    pub path: String,
    pub rel_path: String,
    pub name: String,
    pub ext: String,
    pub size: u64,
    pub mtime: i64,
    pub kind: DocKind,
    pub indexed_at: Timestamp,
    /// Why content extraction was skipped, when it was. Surfaced in the UI so
    /// metadata-only documents are never mistaken for indexed content.
    pub extract_note: Option<String>,
}

/// Search input. Kept explicit so the UI cannot accidentally widen scope.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchQuery {
    pub text: String,
    #[serde(default)]
    pub folder_id: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: u32,
}

fn default_limit() -> u32 {
    20
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub document: Document,
    /// Matched excerpt with «guillemets» around the terms.
    pub excerpt: String,
    /// bm25 score (lower is a better match); negative values are common.
    pub score: f64,
    /// Which chunk ordinal the excerpt came from, for "open at" behaviour.
    pub chunk_index: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexReport {
    pub folder_id: String,
    pub scanned: u64,
    pub added: u64,
    pub updated: u64,
    pub unchanged: u64,
    pub removed: u64,
    pub skipped: u64,
    pub bytes_read: u64,
    pub duration_ms: u64,
}

impl IndexReport {
    pub fn empty(folder_id: &str) -> Self {
        Self {
            folder_id: folder_id.to_string(),
            scanned: 0,
            added: 0,
            updated: 0,
            unchanged: 0,
            removed: 0,
            skipped: 0,
            bytes_read: 0,
            duration_ms: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MemoryKind {
    Preference,
    Project,
    Decision,
    Architecture,
    File,
    Task,
    Note,
    Research,
}

/// Where a memory came from. Provenance is mandatory: a memory without a
/// source is indistinguishable from a fabrication.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Provenance {
    /// `user` (typed by the user) or `agent:<agent-id>`.
    pub origin: String,
    /// Optional pointer: file path, conversation id, URL, commit.
    #[serde(default)]
    pub source_ref: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// Distinguishes what the user asserted from what a model inferred. Only
/// `Confirmed` memories may be injected into a system prompt as fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    Confirmed,
    Inferred,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Memory {
    pub id: String,
    pub project_id: Option<String>,
    pub kind: MemoryKind,
    pub title: String,
    pub body: String,
    pub provenance: Provenance,
    pub confidence: Confidence,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub folder_ids: Vec<String>,
    pub memory_count: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    User,
    Assistant,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    pub id: String,
    pub conversation_id: String,
    pub role: Role,
    pub content: String,
    pub created_at: Timestamp,
    /// Which model produced an assistant message. `None` for user messages and
    /// for messages that never reached a provider.
    pub model_id: Option<String>,
    pub provider_id: Option<String>,
    /// Context citations the model was given (file paths, memory ids).
    #[serde(default)]
    pub context_refs: Vec<ContextRef>,
    /// Set when streaming failed part-way, so the UI can show a non-fatal error.
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextRef {
    pub kind: ContextKind,
    pub label: String,
    pub reference: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContextKind {
    File,
    Memory,
    Conversation,
    Manual,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Conversation {
    pub id: String,
    pub project_id: Option<String>,
    pub title: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub model_id: Option<String>,
    pub message_count: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActivityKind {
    Index,
    Search,
    Chat,
    Agent,
    Permission,
    Memory,
    Project,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActivityStatus {
    Ok,
    Denied,
    Failed,
    Pending,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityRecord {
    pub id: String,
    pub ts: Timestamp,
    pub kind: ActivityKind,
    /// `user`, `system` or `agent:<id>`.
    pub actor: String,
    pub summary: String,
    /// Structured detail. Already redacted before insert.
    pub detail: serde_json::Value,
    pub status: ActivityStatus,
    /// True when at least one value in `detail` was redacted.
    pub redacted: bool,
}

/// Definitions of the built-in agents. A definition is data, not code, so the
/// permission manifest can be reviewed and displayed verbatim.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSpec {
    pub id: String,
    pub name: String,
    pub purpose: String,
    pub system_prompt: String,
    pub capabilities: Vec<crate::permissions::Capability>,
    /// How much of the user's indexed corpus the agent may read.
    #[serde(default)]
    pub needs_search: bool,
    /// Whether the agent may propose file writes (always approval-gated).
    #[serde(default)]
    pub can_propose_writes: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProviderKind {
    /// Deterministic, offline, for tests and UI development.
    Mock,
    /// Any OpenAI-compatible `/v1/chat/completions` endpoint.
    OpenAiCompatible,
    /// A local llama.cpp server speaking the same protocol.
    Local,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInfo {
    pub id: String,
    pub label: String,
    pub kind: ProviderKind,
    /// Base URL. `None` for the mock provider.
    pub base_url: Option<String>,
    pub models: Vec<String>,
    pub default_model: Option<String>,
    /// Whether a credential is stored for this provider (never the value).
    pub has_credential: bool,
    /// Local providers run on this machine; cloud ones leave it.
    pub is_local: bool,
    pub enabled: bool,
    pub last_check: Option<ProviderCheck>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderCheck {
    pub at: Timestamp,
    pub ok: bool,
    pub message: String,
    pub latency_ms: Option<u64>,
}

/// Which providers may be used. `LocalOnly` is the default and never silently
/// escalates to a network provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RoutingPolicy {
    LocalOnly,
    ExplicitOnly,
    CloudAllowed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RunStatus {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
    AwaitingApproval,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentRun {
    pub id: String,
    pub agent_id: String,
    pub task: String,
    pub status: RunStatus,
    pub started_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    pub error: Option<String>,
    pub result: Option<String>,
}

/// A reviewable file-write proposal. The runtime never writes directly.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteProposal {
    pub id: String,
    pub run_id: Option<String>,
    pub path: String,
    pub before: String,
    pub after: String,
    pub created_at: Timestamp,
    pub status: ProposalStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProposalStatus {
    Pending,
    Applied,
    Rejected,
}
