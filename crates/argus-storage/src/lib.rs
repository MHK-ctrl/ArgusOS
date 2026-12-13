//! SQLite persistence for ArgusOS.
//!
//! Deliberately one embedded database (no server) with explicit migrations.
//! Every table is created by a numbered migration so an existing install can be
//! upgraded in place, and `PRAGMA user_version` records the applied version.

mod activity;
mod approvals;
mod conversations;
mod db;
mod documents;
mod folders;
mod memory;
mod projects;
mod proposals;
mod providers;

pub use activity::NewActivity;
pub use approvals::StoredApproval;
pub use conversations::NewMessage;
pub use db::{Db, SCHEMA_VERSION};
pub use documents::{SearchOptions, StoredChunk};
pub use memory::NewMemory;

#[cfg(test)]
mod tests;
