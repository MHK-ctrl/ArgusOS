//! ArgusOS core: shared domain types, configuration and error taxonomy.
//!
//! This crate intentionally contains **no I/O**. Everything here is plain data
//! so that storage, indexing, providers, the runtime and the desktop shell can
//! all depend on it without creating cycles.

pub mod config;
pub mod error;
pub mod ids;
pub mod models;
pub mod permissions;

pub use config::{ArgusConfig, IndexingConfig};
pub use error::{ArgusError, Result};
pub use ids::new_id;
pub use models::*;
pub use permissions::{Capability, Decision, PermissionGrant, PermissionRequest};
