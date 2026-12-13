use serde::Serialize;

/// Events the runtime pushes to a surface. Deliberately a closed enum: adding a
/// UI event requires a code change, which keeps the IPC contract reviewable.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ArgusEvent {
    ChatStarted {
        conversation_id: String,
        run_id: String,
    },
    ChatDelta {
        conversation_id: String,
        delta: String,
    },
    ChatCompleted {
        conversation_id: String,
        message_id: String,
        model: String,
        provider: String,
        prompt_tokens: Option<u32>,
        completion_tokens: Option<u32>,
    },
    ChatFailed {
        conversation_id: String,
        message: String,
    },
    ChatCancelled {
        conversation_id: String,
    },
    AgentRunChanged {
        run_id: String,
        status: String,
    },
    IndexProgress {
        folder_id: String,
        scanned: u64,
        added: u64,
        skipped: u64,
    },
    IndexFinished {
        folder_id: String,
        added: u64,
        updated: u64,
        removed: u64,
        skipped: u64,
        duration_ms: u64,
    },
    Notice {
        level: String,
        message: String,
    },
}

pub trait EventSink: Send + Sync {
    fn emit(&self, event: &ArgusEvent);
}

/// Used by tests and by non-interactive CLI commands.
pub struct NullSink;

impl EventSink for NullSink {
    fn emit(&self, _event: &ArgusEvent) {}
}
