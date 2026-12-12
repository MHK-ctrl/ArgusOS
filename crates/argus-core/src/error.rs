use thiserror::Error;

pub type Result<T, E = ArgusError> = std::result::Result<T, E>;

/// One error type for the whole platform so callers can distinguish *policy*
/// denials (which the UI must surface as denials) from *failures*.
#[derive(Debug, Error)]
pub enum ArgusError {
    #[error("storage error: {0}")]
    Storage(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("invalid input: {0}")]
    Invalid(String),

    /// A capability check failed. Never rendered as "unavailable": the user
    /// must see that this was a policy decision, not a bug.
    #[error("permission denied: {0}")]
    Denied(String),

    #[error("provider error: {0}")]
    Provider(String),

    #[error("operation cancelled")]
    Cancelled,

    #[error("io error: {0}")]
    Io(String),

    #[error("unsupported on this platform: {0}")]
    Unsupported(String),
}

impl From<std::io::Error> for ArgusError {
    fn from(value: std::io::Error) -> Self {
        ArgusError::Io(value.to_string())
    }
}

#[cfg(feature = "sqlite")]
impl From<rusqlite::Error> for ArgusError {
    fn from(value: rusqlite::Error) -> Self {
        ArgusError::Storage(value.to_string())
    }
}

impl From<serde_json::Error> for ArgusError {
    fn from(value: serde_json::Error) -> Self {
        ArgusError::Invalid(format!("json: {value}"))
    }
}
