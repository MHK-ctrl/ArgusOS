//! Credential storage.
//!
//! **macOS:** the login Keychain is accessed through the `/usr/bin/security`
//! command. The secret is written to the tool's stdin and read from its stdout;
//! it never appears in a process argument, an environment variable, a temporary
//! file, or a log line. (v0.1 passed the value as `-w <secret>`, which briefly
//! exposed it in the process list; that argument path has been removed.)
//!
//! **Linux:** a 0600 file under the Argus home. There is no cross-distro
//! secret-service assumption in v0.2; the fallback is reported by `doctor` and
//! documented as weaker than the macOS Keychain. It never uses process
//! arguments.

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
        let _ = data_dir; // macOS stores credentials in the Keychain, not on disk.
        Box::new(KeychainStore::new("ArgusOS"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        Box::new(FileSecretStore::new(data_dir.join("secrets")))
    }
}

/// macOS Keychain, generic password item per key.
///
/// The value is written to the `security` tool's **stdin** (it prompts twice for
/// a new password) and read back from its stdout. It is never placed in argv,
/// so `ps`/process inspection cannot see it, and the item keeps the Keychain
/// access policy the OS tool creates (which survives app rebuilds better than
/// an ad-hoc-signed binary's own ACL).
pub struct KeychainStore {
    service: String,
    tool: PathBuf,
}

impl KeychainStore {
    pub fn new(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
            tool: PathBuf::from("/usr/bin/security"),
        }
    }
}

impl SecretStore for KeychainStore {
    fn set(&self, key: &str, value: &str) -> Result<()> {
        if value.contains('\n') || value.contains('\r') {
            return Err(ArgusError::Invalid(
                "credentials containing newlines are not supported".into(),
            ));
        }
        let mut child = std::process::Command::new(&self.tool)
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
            ])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| ArgusError::Unsupported(format!("keychain tool unavailable: {e}")))?;

        {
            use std::io::Write;
            let stdin = child
                .stdin
                .as_mut()
                .ok_or_else(|| ArgusError::Unsupported("could not open keychain stdin".into()))?;
            // The tool asks for the password and a confirmation.
            let mut payload = String::with_capacity(value.len() * 2 + 2);
            payload.push_str(value);
            payload.push('\n');
            payload.push_str(value);
            payload.push('\n');
            stdin.write_all(payload.as_bytes()).map_err(|e| {
                ArgusError::Unsupported(format!("could not write to keychain: {e}"))
            })?;
        }

        let output = child
            .wait_with_output()
            .map_err(|e| ArgusError::Unsupported(format!("keychain tool failed: {e}")))?;
        if output.status.success() {
            return Ok(());
        }
        // The tool's stderr contains prompts/status, never the secret; the exit
        // status is enough to report a failure without echoing anything.
        Err(ArgusError::Unsupported(format!(
            "macOS Keychain rejected the credential (status {})",
            output.status.code().unwrap_or(-1)
        )))
    }

    fn get(&self, key: &str) -> Result<Option<String>> {
        let output = std::process::Command::new(&self.tool)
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
            .stdin(std::process::Stdio::null())
            .output()
            .map_err(|e| ArgusError::Unsupported(format!("keychain tool unavailable: {e}")))?;
        if !output.status.success() {
            // Not found, locked, or ACL-denied: no usable credential. The caller
            // treats this as "no credential" rather than failing the whole app.
            return Ok(None);
        }
        let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(if value.is_empty() { None } else { Some(value) })
    }

    fn delete(&self, key: &str) -> Result<()> {
        let _ = std::process::Command::new(&self.tool)
            .args([
                "delete-generic-password",
                "-a",
                "argusos",
                "-s",
                &self.service,
                "-l",
                key,
            ])
            .stdin(std::process::Stdio::null())
            .output();
        Ok(())
    }

    fn is_available(&self) -> bool {
        self.tool.exists()
    }

    fn describe(&self) -> String {
        "macOS Keychain via /usr/bin/security (secret passed on stdin, never argv)".into()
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
        // Test-only value; never a real credential.
        store
            .set("provider:local", "test-value-not-a-real-key")
            .unwrap();
        assert_eq!(
            store.get("provider:local").unwrap().as_deref(),
            Some("test-value-not-a-real-key")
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
        store.delete("provider:local").unwrap();
    }

    /// Opt-in: touches the developer's real login Keychain with a throwaway
    /// service name. Disabled by default so CI never prompts for keychain
    /// access. Run with `ARGUS_KEYCHAIN_TEST=1 cargo test -p argus-security`.
    #[cfg(target_os = "macos")]
    #[test]
    fn keychain_roundtrip_has_no_argv_path() {
        if std::env::var_os("ARGUS_KEYCHAIN_TEST").is_none() {
            return;
        }
        let service = format!("ArgusOS-selftest-{}", std::process::id());
        let store = KeychainStore::new(&service);
        let value = "selftest-value-not-a-real-credential";
        store.set("probe", value).expect("keychain set");
        assert_eq!(store.get("probe").unwrap().as_deref(), Some(value));
        store.delete("probe").expect("keychain delete");
        assert!(store.get("probe").unwrap().is_none());
        assert!(store.describe().contains("never argv"));
    }
}
