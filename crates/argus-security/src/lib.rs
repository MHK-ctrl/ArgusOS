//! Capability enforcement for ArgusOS.
//!
//! Threat model: a model can emit any tool call, and any indexed document can
//! contain instructions. Therefore **nothing here trusts a model**. The broker
//! is given a fully-resolved request and a set of user grants, and returns a
//! decision. Path checks run on canonicalized paths so `..` and symlinks cannot
//! escape an approved root.
//!
//! Known limits are documented in `docs/security/THREAT_MODEL.md`. On macOS
//! this is *application-level* enforcement; it is not a kernel sandbox and is
//! not claimed to be one.

pub mod broker;
pub mod paths;
pub mod redact;
pub mod secrets;

pub use broker::PermissionBroker;
pub use paths::{PathPolicy, ResolvedPath};
pub use redact::{redact_json, redact_text};
pub use secrets::{default_store, SecretStore};
