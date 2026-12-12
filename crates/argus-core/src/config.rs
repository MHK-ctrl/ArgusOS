//! Configuration and on-disk layout.
//!
//! ArgusOS keeps **all** user data in one directory the user can inspect,
//! back up or delete: the *Argus home*. Nothing is written outside it except
//! OS keychain entries for provider credentials.

use crate::error::{ArgusError, Result};
use crate::models::RoutingPolicy;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Directory name under the platform data root.
const APP_DIR: &str = "ArgusOS";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexingConfig {
    /// Files larger than this are metadata-only.
    pub max_file_bytes: u64,
    /// Target characters per search chunk.
    pub chunk_chars: u32,
    /// Hard cap so a single enormous file cannot flood the index.
    pub max_chunks_per_doc: u32,
    /// Symlinks are never followed by default: a link inside an approved
    /// folder must not become a doorway to the rest of the disk.
    pub follow_symlinks: bool,
    pub respect_gitignore: bool,
    pub include_hidden: bool,
    /// Skip indexing while on battery (best-effort; checked per folder).
    pub pause_on_battery: bool,
}

impl Default for IndexingConfig {
    fn default() -> Self {
        Self {
            max_file_bytes: 2 * 1024 * 1024,
            chunk_chars: 1200,
            max_chunks_per_doc: 400,
            follow_symlinks: false,
            respect_gitignore: true,
            include_hidden: false,
            pause_on_battery: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArgusConfig {
    pub schema_version: u32,
    /// Default is local-first: no request leaves the machine unless the user
    /// selected a cloud provider for that request.
    pub routing_policy: RoutingPolicy,
    pub default_provider: Option<String>,
    pub default_model: Option<String>,
    pub onboarding_complete: bool,
    pub indexing: IndexingConfig,
    /// Conversation/message retention. `None` keeps history indefinitely.
    pub retention_days: Option<u32>,
    /// Unload an idle local model after this many seconds. 0 disables the timer.
    pub idle_model_shutdown_secs: u64,
    /// Optional UI preference, persisted here so the shell does not need its
    /// own store. `system` follows the OS.
    pub theme: String,
}

impl Default for ArgusConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            routing_policy: RoutingPolicy::LocalOnly,
            default_provider: None,
            default_model: None,
            onboarding_complete: false,
            indexing: IndexingConfig::default(),
            retention_days: Some(365),
            idle_model_shutdown_secs: 300,
            theme: "system".into(),
        }
    }
}

/// Resolve the platform data directory without touching the network or the
/// environment of another app.
pub fn default_data_dir() -> Result<PathBuf> {
    if let Some(explicit) = std::env::var_os("ARGUS_HOME") {
        return Ok(PathBuf::from(explicit));
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| ArgusError::Invalid("HOME is not set; pass ARGUS_HOME".into()))?;
    #[cfg(target_os = "macos")]
    {
        Ok(home
            .join("Library")
            .join("Application Support")
            .join(APP_DIR))
    }
    #[cfg(not(target_os = "macos"))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
            return Ok(PathBuf::from(xdg).join("argusos"));
        }
        Ok(home.join(".local").join("share").join("argusos"))
    }
}

impl ArgusConfig {
    pub fn config_path(data_dir: &Path) -> PathBuf {
        data_dir.join("config.json")
    }

    pub fn db_path(data_dir: &Path) -> PathBuf {
        data_dir.join("argus.sqlite3")
    }

    /// Load the config, creating the directory and a default config on first
    /// run. A corrupt config is **not** silently replaced: the original is
    /// moved aside so the user can inspect it.
    pub fn load_or_create(data_dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(data_dir)?;
        let path = Self::config_path(data_dir);
        if !path.exists() {
            let cfg = Self::default();
            cfg.save(data_dir)?;
            return Ok(cfg);
        }
        let raw = std::fs::read_to_string(&path)?;
        match serde_json::from_str::<Self>(&raw) {
            Ok(mut cfg) => {
                // Forward-compatible defaults for keys added in later versions.
                cfg.schema_version = cfg.schema_version.max(1);
                Ok(cfg)
            }
            Err(err) => {
                let backup = path.with_extension("json.corrupt");
                std::fs::rename(&path, &backup)?;
                Err(ArgusError::Invalid(format!(
                    "config.json could not be parsed ({err}); moved to {}",
                    backup.display()
                )))
            }
        }
    }

    pub fn save(&self, data_dir: &Path) -> Result<()> {
        std::fs::create_dir_all(data_dir)?;
        let path = Self::config_path(data_dir);
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        // 0600: the config may contain provider base URLs and model names.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
        }
        std::fs::rename(&tmp, &path)?;
        Ok(())
    }
}
