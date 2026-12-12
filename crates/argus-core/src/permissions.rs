use serde::{Deserialize, Serialize};
use std::fmt;

/// A capability is a *verb on a resource class*, never a resource itself.
///
/// The strings are part of the public contract: they appear in permission
/// manifests shipped with agents, in the audit log and in the UI. They match
/// the capability list in `docs/architecture/security.md` exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    #[serde(rename = "filesystem.read")]
    FilesystemRead,
    #[serde(rename = "filesystem.write")]
    FilesystemWrite,
    #[serde(rename = "filesystem.delete")]
    FilesystemDelete,
    #[serde(rename = "filesystem.list")]
    FilesystemList,
    #[serde(rename = "network.access")]
    NetworkAccess,
    #[serde(rename = "process.execute")]
    ProcessExecute,
    #[serde(rename = "clipboard.read")]
    ClipboardRead,
    #[serde(rename = "clipboard.write")]
    ClipboardWrite,
    #[serde(rename = "application.launch")]
    ApplicationLaunch,
}

impl Capability {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::FilesystemRead => "filesystem.read",
            Self::FilesystemWrite => "filesystem.write",
            Self::FilesystemDelete => "filesystem.delete",
            Self::FilesystemList => "filesystem.list",
            Self::NetworkAccess => "network.access",
            Self::ProcessExecute => "process.execute",
            Self::ClipboardRead => "clipboard.read",
            Self::ClipboardWrite => "clipboard.write",
            Self::ApplicationLaunch => "application.launch",
        }
    }

    pub fn is_filesystem(self) -> bool {
        matches!(
            self,
            Self::FilesystemRead
                | Self::FilesystemWrite
                | Self::FilesystemDelete
                | Self::FilesystemList
        )
    }

    /// Parsing is explicit (no `FromStr` magic) so unknown capability names in
    /// a third-party manifest are rejected rather than silently ignored.
    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "filesystem.read" => Self::FilesystemRead,
            "filesystem.write" => Self::FilesystemWrite,
            "filesystem.delete" => Self::FilesystemDelete,
            "filesystem.list" => Self::FilesystemList,
            "network.access" => Self::NetworkAccess,
            "process.execute" => Self::ProcessExecute,
            "clipboard.read" => Self::ClipboardRead,
            "clipboard.write" => Self::ClipboardWrite,
            "application.launch" => Self::ApplicationLaunch,
            _ => return None,
        })
    }
}

impl fmt::Display for Capability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What an agent asks for. `resource` is opaque to `argus-core`; the security
/// crate decides how to interpret it (a path for filesystem capabilities, a
/// host for network access, …).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRequest {
    pub agent_id: String,
    pub capability: Capability,
    pub resource: String,
    /// Free-form reason shown in the approval dialog.
    #[serde(default)]
    pub reason: String,
}

/// The broker's answer. `NeedsApproval` is *not* a soft allow: nothing runs
/// until the user resolves it, and the resolution is recorded in `activity`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Decision {
    Allow {
        /// Machine-readable justification, e.g. `grant:scope-prefix`.
        rule: String,
    },
    NeedsApproval {
        reason: String,
        /// Stable id the UI echoes back when the user approves or denies.
        request_id: String,
    },
    Deny {
        reason: String,
    },
}

impl Decision {
    pub fn is_allow(&self) -> bool {
        matches!(self, Self::Allow { .. })
    }
}

/// A granted permission is always scoped: `(capability, resource prefix)`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionGrant {
    pub id: String,
    pub agent_id: String,
    pub capability: Capability,
    pub scope: String,
    pub granted_at: i64,
    pub expires_at: Option<i64>,
    pub note: String,
}
