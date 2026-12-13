use argus_core::error::{ArgusError, Result};
use argus_core::permissions::Capability;
use std::fs::File;
use std::path::{Component, Path, PathBuf};

/// Filenames that are never indexed and never readable by an agent, even inside
/// an approved folder. Credentials are denied by *name*, so a user cannot
/// accidentally expose them by indexing `~/Documents`.
const DENIED_NAMES: &[&str] = &[
    ".env",
    ".env.local",
    ".netrc",
    ".git-credentials",
    ".npmrc",
    ".pypirc",
    "id_rsa",
    "id_ed25519",
    "id_ecdsa",
    "known_hosts",
    "credentials.json",
    "client_secret.json",
    "token.json",
    "service-account.json",
    "keychain",
];

const DENIED_DIRS: &[&str] = &[".ssh", ".gnupg", ".aws", ".kube", "Keychains", ".config/gh"];
const DENIED_EXTS: &[&str] = &["pem", "key", "p12", "pfx", "kdbx", "jks", "keystore"];

/// A canonicalized path plus the root that authorized it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPath {
    pub path: PathBuf,
    pub root: PathBuf,
}

/// The set of roots an agent may touch. Roots are canonicalized once, at
/// construction, so later comparisons are byte-exact and cannot be fooled by a
/// root itself being a symlink.
#[derive(Debug, Clone, Default)]
pub struct PathPolicy {
    roots: Vec<PathBuf>,
}

impl PathPolicy {
    pub fn new(roots: impl IntoIterator<Item = PathBuf>) -> Result<Self> {
        let mut canonical = Vec::new();
        for root in roots {
            let resolved = std::fs::canonicalize(&root).map_err(|e| {
                ArgusError::Invalid(format!("root {} is not readable: {e}", root.display()))
            })?;
            if !resolved.is_dir() {
                return Err(ArgusError::Invalid(format!(
                    "root {} is not a directory",
                    resolved.display()
                )));
            }
            if is_denied_path(&resolved) {
                return Err(ArgusError::Denied(format!(
                    "{} is a protected location and cannot be an approved root",
                    resolved.display()
                )));
            }
            canonical.push(resolved);
        }
        Ok(Self { roots: canonical })
    }

    pub fn roots(&self) -> &[PathBuf] {
        &self.roots
    }

    pub fn is_empty(&self) -> bool {
        self.roots.is_empty()
    }

    /// Resolve a requested path for `capability`.
    ///
    /// * `Read`/`List` require the file to exist so symlinks can be resolved.
    /// * `Write` allows a non-existent leaf, but its parent must canonicalize
    ///   inside a root.
    pub fn resolve(&self, requested: &Path, capability: Capability) -> Result<ResolvedPath> {
        if requested.as_os_str().is_empty() {
            return Err(ArgusError::Invalid("empty path".into()));
        }
        // Reject `..` before touching the filesystem: `canonicalize` would
        // resolve it, but an explicit rejection is easier to audit and also
        // catches the non-existent-leaf case.
        if requested
            .components()
            .any(|c| matches!(c, Component::ParentDir))
        {
            return Err(ArgusError::Denied(format!(
                "path traversal is not permitted: {}",
                requested.display()
            )));
        }

        let absolute = if requested.is_absolute() {
            requested.to_path_buf()
        } else {
            let cwd = std::env::current_dir()?;
            cwd.join(requested)
        };

        let resolved = if absolute.exists() {
            std::fs::canonicalize(&absolute).map_err(|e| {
                ArgusError::Invalid(format!("cannot resolve {}: {e}", absolute.display()))
            })?
        } else {
            if !matches!(capability, Capability::FilesystemWrite) {
                return Err(ArgusError::NotFound(absolute.display().to_string()));
            }
            let parent = absolute
                .parent()
                .ok_or_else(|| ArgusError::Invalid("path has no parent".into()))?;
            let parent = std::fs::canonicalize(parent).map_err(|e| {
                ArgusError::Invalid(format!("parent {} is not readable: {e}", parent.display()))
            })?;
            let name = absolute
                .file_name()
                .ok_or_else(|| ArgusError::Invalid("path has no file name".into()))?;
            parent.join(name)
        };

        if is_denied_path(&resolved) {
            return Err(ArgusError::Denied(format!(
                "{} is a protected file and cannot be accessed by an agent",
                resolved.display()
            )));
        }

        // `Path::starts_with` compares whole components, so `/a/bc` is not
        // treated as living under `/a/b`.
        let root = self
            .roots
            .iter()
            .find(|root| resolved.starts_with(root))
            .ok_or_else(|| {
                ArgusError::Denied(format!(
                    "{} is outside every approved folder",
                    resolved.display()
                ))
            })?;

        Ok(ResolvedPath {
            path: resolved,
            root: root.clone(),
        })
    }

    /// Resolve **and open** a file, then verify that the *opened object* really
    /// lives inside an approved root.
    ///
    /// `resolve` alone leaves a race window: a path can be swapped for a
    /// symlink between canonicalisation and `open`. Here the file descriptor is
    /// opened first, its real path is read back from the kernel, and that path
    /// is checked against the same roots. The window is narrowed to the
    /// `open`→`readlink` gap, and a swap after the check cannot affect the
    /// already-open descriptor's identity.
    pub fn open_read(&self, requested: &Path) -> Result<(File, ResolvedPath)> {
        let resolved = self.resolve(requested, Capability::FilesystemRead)?;
        // O_NONBLOCK: opening a FIFO must not hang the process before the
        // regular-file check below can reject it. O_CLOEXEC keeps the handle
        // out of any child process. Both flags are inert for regular files.
        #[cfg(unix)]
        let file = {
            use std::os::unix::fs::OpenOptionsExt;
            std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC)
                .open(&resolved.path)?
        };
        #[cfg(not(unix))]
        let file = File::open(&resolved.path)?;
        let meta = file.metadata()?;
        if !meta.is_file() {
            return Err(ArgusError::Denied(format!(
                "{} is not a regular file",
                resolved.path.display()
            )));
        }
        let opened = opened_file_path(&file).ok_or_else(|| {
            ArgusError::Denied("could not verify the identity of the opened file".into())
        })?;
        let opened = std::fs::canonicalize(&opened).unwrap_or(opened);
        if is_denied_path(&opened) {
            return Err(ArgusError::Denied(format!(
                "{} is a protected file and cannot be accessed by an agent",
                opened.display()
            )));
        }
        let root = self
            .roots
            .iter()
            .find(|root| opened.starts_with(root))
            .ok_or_else(|| {
                ArgusError::Denied(format!(
                    "the opened file {} is outside every approved folder",
                    opened.display()
                ))
            })?
            .clone();
        Ok((file, ResolvedPath { path: opened, root }))
    }
}

/// Resolve the real path of an already-open file descriptor.
///
/// This is a platform facility, not a heuristic: macOS uses
/// `fcntl(F_GETPATH)`, Linux uses `/proc/self/fd/<n>`. If it is unavailable the
/// caller must deny the operation rather than guess.
fn opened_file_path(file: &File) -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        use std::os::fd::AsRawFd;
        let fd = file.as_raw_fd();
        let mut buffer = [0 as libc::c_char; libc::PATH_MAX as usize];
        // F_GETPATH is the supported way to recover the path of an open fd on
        // macOS; /dev/fd/N is not a readable symlink there.
        let rc = unsafe { libc::fcntl(fd, libc::F_GETPATH, buffer.as_mut_ptr()) };
        if rc == -1 {
            return None;
        }
        let cstr = unsafe { std::ffi::CStr::from_ptr(buffer.as_ptr()) };
        Some(PathBuf::from(cstr.to_string_lossy().into_owned()))
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::os::fd::AsRawFd;
        let fd = file.as_raw_fd();
        std::fs::read_link(format!("/proc/self/fd/{fd}")).ok()
    }
    #[cfg(not(unix))]
    {
        let _ = file;
        None
    }
}

/// Hard-coded denials that apply everywhere, including inside an approved root.
pub fn is_denied_path(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    if DENIED_NAMES.iter().any(|d| d.eq_ignore_ascii_case(name)) {
        return true;
    }
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        if DENIED_EXTS.iter().any(|d| d.eq_ignore_ascii_case(ext)) {
            return true;
        }
    }
    let text = path.to_string_lossy();
    DENIED_DIRS.iter().any(|dir| {
        text.split('/')
            .any(|component| component.eq_ignore_ascii_case(dir))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn setup() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("approved");
        let outside = tmp.path().join("private");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(root.join("ok.md"), "hello").unwrap();
        fs::write(outside.join("secret.txt"), "ssh-rsa AAAA").unwrap();
        (tmp, root, outside)
    }

    #[test]
    fn reads_inside_the_root() {
        let (_tmp, root, _outside) = setup();
        let policy = PathPolicy::new([root.clone()]).unwrap();
        let resolved = policy
            .resolve(&root.join("ok.md"), Capability::FilesystemRead)
            .expect("allowed");
        assert!(resolved.path.ends_with("ok.md"));
    }

    #[test]
    fn denies_reads_outside_the_root() {
        let (_tmp, root, outside) = setup();
        let policy = PathPolicy::new([root]).unwrap();
        let err = policy
            .resolve(&outside.join("secret.txt"), Capability::FilesystemRead)
            .unwrap_err();
        assert!(matches!(err, ArgusError::Denied(_)), "got {err:?}");
    }

    #[test]
    fn denies_traversal() {
        let (_tmp, root, _outside) = setup();
        let policy = PathPolicy::new([root.clone()]).unwrap();
        let sneaky = root.join("../private/secret.txt");
        let err = policy
            .resolve(&sneaky, Capability::FilesystemRead)
            .unwrap_err();
        assert!(matches!(err, ArgusError::Denied(_)), "got {err:?}");
    }

    #[cfg(unix)]
    #[test]
    fn denies_symlink_escape() {
        let (_tmp, root, outside) = setup();
        let link = root.join("looks-inside.txt");
        std::os::unix::fs::symlink(outside.join("secret.txt"), &link).unwrap();
        let policy = PathPolicy::new([root]).unwrap();
        let err = policy
            .resolve(&link, Capability::FilesystemRead)
            .unwrap_err();
        assert!(
            matches!(err, ArgusError::Denied(_)),
            "symlink escape must be denied, got {err:?}"
        );
    }

    #[test]
    fn prefix_collision_is_not_a_match() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("proj");
        let sibling = tmp.path().join("proj-evil");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&sibling).unwrap();
        fs::write(sibling.join("x.txt"), "x").unwrap();
        let policy = PathPolicy::new([root]).unwrap();
        let err = policy
            .resolve(&sibling.join("x.txt"), Capability::FilesystemRead)
            .unwrap_err();
        assert!(matches!(err, ArgusError::Denied(_)), "got {err:?}");
    }

    #[test]
    fn denies_credential_filenames_even_inside_the_root() {
        let (_tmp, root, _outside) = setup();
        fs::write(root.join(".env"), "API_KEY=abc").unwrap();
        fs::write(root.join("server.pem"), "-----BEGIN").unwrap();
        let policy = PathPolicy::new([root.clone()]).unwrap();
        for name in [".env", "server.pem"] {
            let err = policy
                .resolve(&root.join(name), Capability::FilesystemRead)
                .unwrap_err();
            assert!(
                matches!(err, ArgusError::Denied(_)),
                "{name} must be denied, got {err:?}"
            );
        }
    }

    #[test]
    fn write_to_new_file_is_allowed_only_inside_a_root() {
        let (tmp, root, outside) = setup();
        let policy = PathPolicy::new([root.clone()]).unwrap();
        policy
            .resolve(&root.join("new.md"), Capability::FilesystemWrite)
            .expect("new file inside root");
        let err = policy
            .resolve(&outside.join("new.md"), Capability::FilesystemWrite)
            .unwrap_err();
        assert!(matches!(err, ArgusError::Denied(_)), "got {err:?}");
        drop(tmp);
    }
}
