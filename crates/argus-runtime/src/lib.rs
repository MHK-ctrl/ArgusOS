//! The ArgusOS runtime: orchestration shared by the desktop shell and the CLI.
//!
//! Nothing platform-specific lives here. The Tauri layer adapts `EventSink` to
//! window events; the CLI adapts it to stdout. Both call the same service, so
//! behaviour cannot drift between the two surfaces.

mod agents;
mod chat;
mod context;
mod events;
pub mod service;
mod tools;

pub use agents::builtin_agents;
pub use context::ContextBundle;
pub use events::{ArgusEvent, EventSink, NullSink};
pub use service::{
    ArgusService, ChatStart, ChatStartAck, DoctorCheck, IndexHandle, NewMemoryInput, ProviderInput,
    StatusSnapshot,
};
pub use tools::ToolOutcome;

#[cfg(test)]
mod tests;
