//! Credential storage.
//!
//! macOS: the login Keychain via the `security` CLI (the value is passed as an
//! argument, which is visible to processes of the same user for the duration of
//! the call — documented, not hidden).
//! Linux: a 0600 file under the Argus home, because there is no single
//! cross-distro secret service in scope for v0.1. The fallback is reported in
//! `doctor` so users know exactly what they have.

use argus_core::error::{ArgusError, Result};
use std::path::{Path, PathBuf};

pub trait SecretStore: Send + Sync {
    fn set(&self, key: &str, value: &str) -> Result<()>;
    fn get(&self, key: &str) -> Result<Option<String>>;
    fn delete(&self, key: &str) -> Result<()>;
    fn is_available(&self) -> bool;
    fn describe(&self) -> String;
}

pub fn default_store(data_dir: &Path) -> Box<dyn SecretStore> {
    #[cfg(target_os = "macos")]
    {
        if Path::new("/usr/bin/security").exists() {
            return Box::new(KeychainStore::new("ArgusOS"));
        }
        Box::new(FileSecretStore::new(data_dir.join("secrets")))
    }
    #[cfg(not(target_os = "macos"))]
    {
        Box::new(FileSecretStore::new(data_dir.join("secrets")))
    }
}

/// macOS Keychain, generic password item per key.
pub struct KeychainStore {
    service: String,
}

impl KeychainStore {
    pub fn new(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
        }
    }
}

impl SecretStore for KeychainStore {
    fn set(&self, key: &str, value: &str) -> Result<()> {
        let status = std::process::Command::new("/usr/bin/security")
            .args([
                "add-generic-password",
                "-U",
                "-a",
                "argusos",
                "-s",
                &self.service,
                "-l",
                key,
                "-w",
                value,
            ])
            .status()
            .map_err(|e| ArgusError::Unsupported(format!("keychain unavailable: {e}")))?;
        if status.success() {
            Ok(())
        } else {
            Err(ArgusError::Unsupported(
                "keychain rejected the credential".into(),
            ))
        }
    }

    fn get(&self, key: &str) -> Result<Option<String>> {
        let output = std::process::Command::new("/usr/bin/security")
            .args([
                "find-generic-password",
                "-a",
                "argusos",
                "-s",
                &self.service,
                "-l",
                key,
                "-w",
            ])
            .output()
            .map_err(|e| ArgusError::Unsupported(format!("keychain unavailable: {e}")))?;
        if !output.status.success() {
            return Ok(None);
        }
        let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(if value.is_empty() { None } else { Some(value) })
    }

    fn delete(&self, key: &str) -> Result<()> {
        let _ = std::process::Command::new("/usr/bin/security")
            .args([
                "delete-generic-password",
                "-a",
                "argusos",
                "-s",
                &self.service,
                "-l",
                key,
            ])
            .output();
        Ok(())
    }

    fn is_available(&self) -> bool {
        Path::new("/usr/bin/security").exists()
    }

    fn describe(&self) -> String {
        "macOS Keychain (login keychain, service “ArgusOS”)".into()
    }
}

/// Linux/no-keychain fallback. Files are 0600 inside a 0700 directory.
pub struct FileSecretStore {
    dir: PathBuf,
}

impl FileSecretStore {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    fn path_for(&self, key: &str) -> PathBuf {
        let safe: String = key
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == ':' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        self.dir.join(format!("{safe}.secret"))
    }

    fn ensure_dir(&self) -> Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&self.dir, std::fs::Permissions::from_mode(0o700))?;
        }
        Ok(())
    }
}

impl SecretStore for FileSecretStore {
    fn set(&self, key: &str, value: &str) -> Result<()> {
        self.ensure_dir()?;
        let path = self.path_for(key);
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, value.as_bytes())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
        }
        std::fs::rename(&tmp, &path)?;
        Ok(())
    }

    fn get(&self, key: &str) -> Result<Option<String>> {
        match std::fs::read_to_string(self.path_for(key)) {
            Ok(value) => Ok(Some(value)),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err.into()),
        }
    }

    fn delete(&self, key: &str) -> Result<()> {
        match std::fs::remove_file(self.path_for(key)) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(err.into()),
        }
    }

    fn is_available(&self) -> bool {
        true
    }

    fn describe(&self) -> String {
        format!(
            "file-based store at {} (0600, no OS keychain integration on this platform)",
            self.dir.display()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_store_roundtrip_and_permissions() {
        let tmp = tempfile::tempdir().unwrap();
        let store = FileSecretStore::new(tmp.path().join("secrets"));
        store.set("provider:local", "sk-test-value").unwrap();
        assert_eq!(
            store.get("provider:local").unwrap().as_deref(),
            Some("sk-test-value")
        );

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let path = store.path_for("provider:local");
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600, "secret files must not be group/world readable");
        }

        store.delete("provider:local").unwrap();
        assert!(store.get("provider:local").unwrap().is_none());
        // Deleting twice is a no-op, not an error.
        store.delete("provider:local").unwrap();
    }
}
