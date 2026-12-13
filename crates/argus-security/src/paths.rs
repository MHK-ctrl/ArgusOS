use argus_core::error::{ArgusError, Result};
use argus_core::permissions::Capability;
use std::ffi::{CString, OsStr, OsString};
use std::fs::{File, Metadata, OpenOptions};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

#[cfg(unix)]
use std::os::fd::{AsRawFd, FromRawFd};
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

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

/// Device/inode identity of an opened object. This is not a cryptographic
/// identifier and must not be treated as one; it is used only to detect a
/// directory-entry swap between authorization and the secured operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileIdentity {
    dev: u64,
    ino: u64,
}

/// A canonicalized path plus the root that authorized it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPath {
    pub path: PathBuf,
    pub root: PathBuf,
    /// Identity observed during resolution. `None` is valid only for a
    /// non-existent write target.
    pub identity: Option<FileIdentity>,
}

/// The set of roots an agent may touch. Roots are canonicalized once, at
/// construction, so later comparisons are byte-exact and cannot be fooled by a
/// root itself being a symlink. Their device/inode identity is also retained so
/// a replaced root at the same path is rejected when the secured operation
/// opens it.
#[derive(Debug, Clone, Default)]
pub struct PathPolicy {
    roots: Vec<PathBuf>,
    root_identities: Vec<FileIdentity>,
}

/// An already-opened parent directory plus the final directory-entry name.
///
/// Holding this descriptor prevents a parent-path rename or replacement from
/// redirecting the operation. The leaf name's directory entry can still be
/// changed by a same-user writer with access to that parent directory; callers
/// must treat the final check→rename window as a documented residual race.
pub struct SecuredParent {
    dir: File,
    name: OsString,
    target: Option<FileIdentity>,
}

impl PathPolicy {
    pub fn new(roots: impl IntoIterator<Item = PathBuf>) -> Result<Self> {
        let mut canonical = Vec::new();
        let mut identities = Vec::new();
        for root in roots {
            let resolved = std::fs::canonicalize(&root).map_err(|e| {
                ArgusError::Invalid(format!("root {} is not readable: {e}", root.display()))
            })?;
            let meta = std::fs::metadata(&resolved).map_err(|e| {
                ArgusError::Invalid(format!("root {} is not readable: {e}", resolved.display()))
            })?;
            if !meta.is_dir() {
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
            identities.push(file_identity(&meta));
        }
        Ok(Self {
            roots: canonical,
            root_identities: identities,
        })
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
    ///
    /// This is an authorization decision, not a filesystem operation. The
    /// secured operation must reopen from an approved root descriptor and verify
    /// the opened object.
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

        let identity = std::fs::metadata(&resolved)
            .ok()
            .map(|meta| file_identity(&meta));

        Ok(ResolvedPath {
            path: resolved,
            root: root.clone(),
            identity,
        })
    }

    /// Resolve **and open** a file from an approved-root directory descriptor.
    ///
    /// Every component is opened relative to its already-open parent with
    /// `O_NOFOLLOW`; the root descriptor is verified against the device/inode
    /// identity captured when the policy was built. The final object must be a
    /// regular file and must match the identity observed during resolution.
    /// The returned descriptor is the object that was verified; the path is
    /// never reopened after verification.
    pub fn open_read(&self, requested: &Path) -> Result<(File, ResolvedPath)> {
        let resolved = self.resolve(requested, Capability::FilesystemRead)?;
        let root_index = self.root_index(&resolved.root)?;
        let root_identity = self.root_identities[root_index];

        #[cfg(unix)]
        {
            let expected = resolved.identity.ok_or_else(|| {
                ArgusError::Denied("could not bind authorization to an existing object".into())
            })?;
            let root_dir = open_root(&resolved.root, root_identity)?;
            let file = open_beneath_file(&root_dir, &resolved.path, &resolved.root)?;
            let meta = file.metadata()?;
            if !meta.is_file() {
                return Err(ArgusError::Denied(format!(
                    "{} is not a regular file",
                    resolved.path.display()
                )));
            }
            if file_identity(&meta) != expected {
                return Err(ArgusError::Denied(
                    "the file changed after it was authorized; reject the operation and request it again"
                        .into(),
                ));
            }
            Ok((file, resolved))
        }

        #[cfg(not(unix))]
        {
            let _ = (root_identity, resolved);
            Err(ArgusError::Denied(
                "descriptor-relative filesystem access is not supported on this platform".into(),
            ))
        }
    }

    /// Resolve and open the parent directory of a write target, exclusively
    /// relative to the approved root descriptor. The target leaf must not be a
    /// symlink, directory or special file. A non-existent leaf is allowed.
    pub fn open_write_parent(&self, requested: &Path) -> Result<SecuredParent> {
        // Check for symlinks on the requested path BEFORE resolving.
        // This prevents symlink-based escapes where a symlink inside the root
        // points outside the approved boundary.
        #[cfg(unix)]
        {
            // Check if the requested path itself is a symlink
            if let Ok(meta) = std::fs::symlink_metadata(requested) {
                if meta.file_type().is_symlink() {
                    return Err(ArgusError::Denied(
                        "the target is a symlink; proposals cannot replace links".into(),
                    ));
                }
            }
        }

        let resolved = self.resolve(requested, Capability::FilesystemWrite)?;
        let root_index = self.root_index(&resolved.root)?;
        let root_identity = self.root_identities[root_index];

        #[cfg(unix)]
        {
            let root_dir = open_root(&resolved.root, root_identity)?;
            let parent = resolved
                .path
                .parent()
                .ok_or_else(|| ArgusError::Invalid("proposal path has no parent".into()))?;
            let dir = open_beneath_dir(&root_dir, parent, &resolved.root)?;

            // Check if the target is a symlink (in case it was created after resolution)
            let name = resolved
                .path
                .file_name()
                .ok_or_else(|| ArgusError::Invalid("proposal path has no file name".into()))?;
            if let Some((identity, mode)) = statat_nofollow(&dir, name)? {
                let mode = mode as libc::mode_t;
                if mode & libc::S_IFMT == libc::S_IFLNK {
                    return Err(ArgusError::Denied(
                        "the target is a symlink; proposals cannot replace links".into(),
                    ));
                }
                if mode & libc::S_IFMT != libc::S_IFREG {
                    return Err(ArgusError::Denied(
                        "the proposal target is not a regular file".into(),
                    ));
                }
                if resolved.identity != Some(identity) {
                    return Err(ArgusError::Denied(
                        "the proposal target changed after authorization".into(),
                    ));
                }
            } else if resolved.identity.is_some() {
                return Err(ArgusError::Denied(
                    "the proposal target disappeared after authorization".into(),
                ));
            }

            let name = resolved
                .path
                .file_name()
                .ok_or_else(|| ArgusError::Invalid("proposal path has no file name".into()))?
                .to_os_string();

            let target = statat_nofollow(&dir, &name)?.map(|(identity, _)| identity);

            Ok(SecuredParent { dir, name, target })
        }

        #[cfg(not(unix))]
        {
            let _ = (root_identity, resolved);
            Err(ArgusError::Denied(
                "descriptor-relative filesystem access is not supported on this platform".into(),
            ))
        }
    }

    fn root_index(&self, root: &Path) -> Result<usize> {
        self.roots
            .iter()
            .position(|candidate| candidate == root)
            .ok_or_else(|| ArgusError::Denied("authorized root is no longer in the policy".into()))
    }
}

impl SecuredParent {
    /// Read the current target through the secured parent descriptor and verify
    /// that it is still the same object observed at open time.
    pub fn read_current(&self) -> Result<Option<String>> {
        let current = statat_nofollow(&self.dir, &self.name)?;
        match (self.target, current) {
            (None, None) => return Ok(None),
            (Some(expected), Some((actual, _))) if expected == actual => {}
            _ => {
                return Err(ArgusError::Denied(
                    "the proposal target changed after it was reviewed".into(),
                ))
            }
        }
        let mut file = openat_file(
            self.dir.as_raw_fd(),
            &self.name,
            libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC,
            0,
        )?;
        let meta = file.metadata()?;
        if !meta.is_file() {
            return Err(ArgusError::Denied(
                "the proposal target is not a regular file".into(),
            ));
        }
        if Some(file_identity(&meta)) != self.target {
            return Err(ArgusError::Denied(
                "the proposal target changed while it was opened".into(),
            ));
        }
        let mut text = String::new();
        file.read_to_string(&mut text)
            .map_err(|e| ArgusError::Io(e.to_string()))?;
        Ok(Some(text))
    }

    /// Write the approved content through a temporary entry relative to the
    /// secured parent directory, then replace the target. The target identity is
    /// checked again immediately before the rename. The final stat→rename window
    /// remains a same-user directory-writer race; it is documented rather than
    /// claimed eliminated.
    pub fn write_atomic(&self, proposal_id: &str, content: &str) -> Result<()> {
        self.verify_target()?;

        let mut temp_name = OsString::from(".");
        temp_name.push(&self.name);
        temp_name.push(format!(".argus-tmp-{proposal_id}"));
        let temp = openat_file(
            self.dir.as_raw_fd(),
            &temp_name,
            libc::O_WRONLY
                | libc::O_CREAT
                | libc::O_EXCL
                | libc::O_NOFOLLOW
                | libc::O_CLOEXEC,
            0o600,
        )
        .map_err(|err| {
            ArgusError::Invalid(format!(
                "could not create a safe temporary file ({}); reject this proposal if a file already exists at its temporary path",
                err
            ))
        })?;
        let temp_identity = file_identity(&temp.metadata()?);
        let write_result = {
            let mut temp = temp;
            use std::io::Write;
            temp.write_all(content.as_bytes())
                .and_then(|_| temp.sync_all())
        };
        if let Err(err) = write_result {
            self.cleanup_temp(&temp_name, temp_identity);
            return Err(ArgusError::Io(err.to_string()));
        }

        if let Err(err) = self.verify_target() {
            self.cleanup_temp(&temp_name, temp_identity);
            return Err(err);
        }
        if let Err(err) = renameat(
            self.dir.as_raw_fd(),
            &temp_name,
            self.dir.as_raw_fd(),
            &self.name,
        ) {
            self.cleanup_temp(&temp_name, temp_identity);
            return Err(ArgusError::Io(err.to_string()));
        }
        Ok(())
    }

    fn verify_target(&self) -> Result<()> {
        let current = statat_nofollow(&self.dir, &self.name)?;
        let actual = current.map(|(identity, _)| identity);
        if actual != self.target {
            return Err(ArgusError::Denied(
                "the proposal target changed after it was reviewed".into(),
            ));
        }
        Ok(())
    }

    fn cleanup_temp(&self, temp_name: &OsStr, temp_identity: FileIdentity) {
        if let Ok(Some((identity, _))) = statat_nofollow(&self.dir, temp_name) {
            if identity == temp_identity {
                let _ = unlinkat(self.dir.as_raw_fd(), temp_name);
            }
        }
    }
}

#[cfg(unix)]
fn file_identity(meta: &Metadata) -> FileIdentity {
    FileIdentity {
        dev: meta.dev(),
        ino: meta.ino(),
    }
}

#[cfg(not(unix))]
fn file_identity(_meta: &Metadata) -> FileIdentity {
    FileIdentity { dev: 0, ino: 0 }
}

#[cfg(unix)]
fn open_root(root: &Path, expected: FileIdentity) -> Result<File> {
    use std::os::unix::fs::OpenOptionsExt;
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(root)
        .map_err(|e| ArgusError::Denied(format!("could not open the approved root: {e}")))?;
    let actual = file_identity(&file.metadata()?);
    if actual != expected {
        return Err(ArgusError::Denied(
            "the approved root was replaced after approval".into(),
        ));
    }
    Ok(file)
}

#[cfg(unix)]
fn open_beneath_dir(root: &File, target: &Path, root_path: &Path) -> Result<File> {
    let relative = target
        .strip_prefix(root_path)
        .map_err(|_| ArgusError::Denied("the target parent is outside the approved root".into()))?;
    let components: Vec<&OsStr> = relative
        .components()
        .filter_map(|component| match component {
            Component::Normal(name) => Some(name),
            _ => None,
        })
        .collect();
    let mut dir = root.try_clone()?;
    for name in components {
        dir = openat_dir(dir.as_raw_fd(), name)?;
    }
    Ok(dir)
}

#[cfg(unix)]
fn open_beneath_file(root: &File, target: &Path, root_path: &Path) -> Result<File> {
    let relative = target
        .strip_prefix(root_path)
        .map_err(|_| ArgusError::Denied("the target is outside the approved root".into()))?;
    let components: Vec<&OsStr> = relative
        .components()
        .filter_map(|component| match component {
            Component::Normal(name) => Some(name),
            _ => None,
        })
        .collect();
    let (leaf, parents) = components
        .split_last()
        .ok_or_else(|| ArgusError::Denied("a directory cannot be read as a file".into()))?;
    let mut dir = root.try_clone()?;
    for name in parents {
        dir = openat_dir(dir.as_raw_fd(), name)?;
    }
    openat_file(
        dir.as_raw_fd(),
        leaf,
        libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC,
        0,
    )
}

#[cfg(unix)]
fn openat_dir(dirfd: i32, name: &OsStr) -> Result<File> {
    openat_file(
        dirfd,
        name,
        libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC,
        0,
    )
}

#[cfg(unix)]
fn openat_file(dirfd: i32, name: &OsStr, flags: i32, mode: libc::mode_t) -> Result<File> {
    let name = CString::new(name.as_bytes())
        .map_err(|_| ArgusError::Invalid("path contains an embedded NUL byte".into()))?;
    // SAFETY: `dirfd` is an open directory descriptor owned by the caller for
    // the duration of this call; `name` is a valid NUL-terminated C string. The
    // returned descriptor is immediately wrapped in `File`, which owns it.
    let fd = unsafe { libc::openat(dirfd, name.as_ptr(), flags, mode as libc::c_uint) };
    if fd < 0 {
        let err = io::Error::last_os_error();
        if err.raw_os_error() == Some(libc::ELOOP) {
            return Err(ArgusError::Denied(
                "a path component is a symlink; the operation was rejected".into(),
            ));
        }
        return Err(ArgusError::Io(err.to_string()));
    }
    // SAFETY: `fd` is a freshly opened descriptor and is not used elsewhere.
    Ok(unsafe { File::from_raw_fd(fd) })
}

#[cfg(unix)]
fn statat_nofollow(dir: &File, name: &OsStr) -> Result<Option<(FileIdentity, libc::mode_t)>> {
    let cname = CString::new(name.as_bytes())
        .map_err(|_| ArgusError::Invalid("path contains an embedded NUL byte".into()))?;
    // SAFETY: `stat` is plain-old data and is fully initialized by the kernel on
    // success. `dir` and `cname` remain valid for the duration of the call.
    let mut stat: libc::stat = unsafe { std::mem::zeroed() };
    let rc = unsafe {
        libc::fstatat(
            dir.as_raw_fd(),
            cname.as_ptr(),
            &mut stat,
            libc::AT_SYMLINK_NOFOLLOW,
        )
    };
    if rc == 0 {
        let mode = stat.st_mode as libc::mode_t;
        if mode & libc::S_IFMT == libc::S_IFLNK {
            return Err(ArgusError::Denied(
                "the target is a symlink; the operation was rejected".into(),
            ));
        }
        return Ok(Some((
            FileIdentity {
                dev: stat.st_dev as u64,
                ino: stat.st_ino as u64,
            },
            mode,
        )));
    }
    let err = io::Error::last_os_error();
    if err.raw_os_error() == Some(libc::ENOENT) {
        Ok(None)
    } else {
        Err(ArgusError::Io(err.to_string()))
    }
}

#[cfg(unix)]
fn renameat(old_dirfd: i32, old_name: &OsStr, new_dirfd: i32, new_name: &OsStr) -> io::Result<()> {
    let old = CString::new(old_name.as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in old name"))?;
    let new = CString::new(new_name.as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in new name"))?;
    // SAFETY: both names are valid NUL-terminated strings and both descriptors
    // are open directories owned by the caller.
    let rc = unsafe { libc::renameat(old_dirfd, old.as_ptr(), new_dirfd, new.as_ptr()) };
    if rc == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

#[cfg(unix)]
fn unlinkat(dirfd: i32, name: &OsStr) -> io::Result<()> {
    let name = CString::new(name.as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in name"))?;
    // SAFETY: the name is a valid NUL-terminated string and `dirfd` is an open
    // directory descriptor owned by the caller.
    let rc = unsafe { libc::unlinkat(dirfd, name.as_ptr(), 0) };
    if rc == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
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
        let root = tmp.path().join("root");
        let outside = tmp.path().join("outside");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(root.join("ok.md"), "inside").unwrap();
        fs::write(outside.join("secret.txt"), "outside").unwrap();
        (tmp, root, outside)
    }

    #[test]
    fn allows_regular_files_inside_the_root() {
        let (_tmp, root, _outside) = setup();
        let policy = PathPolicy::new([root.clone()]).unwrap();
        let (mut file, resolved) = policy
            .open_read(&root.join("ok.md"))
            .expect("inside file should open");
        let mut text = String::new();
        file.read_to_string(&mut text).unwrap();
        assert_eq!(text, "inside");
        // Compare canonicalized paths since macOS may have /private/var vs /var
        assert_eq!(
            std::fs::canonicalize(&resolved.path).unwrap(),
            std::fs::canonicalize(root.join("ok.md")).unwrap()
        );
    }

    #[test]
    fn denies_outside_root() {
        let (_tmp, root, outside) = setup();
        let policy = PathPolicy::new([root]).unwrap();
        let err = policy.open_read(&outside.join("secret.txt")).unwrap_err();
        assert!(err.to_string().contains("outside"), "got {err:?}");
    }

    #[test]
    fn denies_parent_traversal() {
        let (_tmp, root, outside) = setup();
        let policy = PathPolicy::new([root.clone()]).unwrap();
        let sneaky = root.join("..").join(outside.file_name().unwrap());
        let err = policy.open_read(&sneaky).unwrap_err();
        assert!(err.to_string().contains("traversal"), "got {err:?}");
    }

    #[test]
    fn denies_symlink_escape() {
        let (_tmp, root, outside) = setup();
        let link = root.join("link");
        std::os::unix::fs::symlink(outside.join("secret.txt"), &link).unwrap();
        let policy = PathPolicy::new([root]).unwrap();
        let err = policy.open_read(&link).unwrap_err();
        assert!(
            err.to_string().contains("outside") || err.to_string().contains("symlink"),
            "symlink escape must be denied, got {err:?}"
        );
    }

    #[test]
    fn denies_sibling_prefix_collision() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("root");
        let sibling = tmp.path().join("root-other");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&sibling).unwrap();
        fs::write(sibling.join("x.txt"), "x").unwrap();
        let policy = PathPolicy::new([root]).unwrap();
        assert!(policy.open_read(&sibling.join("x.txt")).is_err());
    }

    #[test]
    fn protected_names_are_denied_even_with_write_access() {
        let (_tmp, root, _outside) = setup();
        let policy = PathPolicy::new([root.clone()]).unwrap();
        for name in [".env", "id_rsa", "server.pem", "client.p12"] {
            assert!(
                policy
                    .resolve(&root.join(name), Capability::FilesystemWrite)
                    .is_err(),
                "{name} must be denied"
            );
        }
    }

    #[test]
    fn write_resolution_allows_a_new_leaf_inside_root() {
        let (_tmp, root, outside) = setup();
        let policy = PathPolicy::new([root.clone()]).unwrap();
        assert!(policy
            .resolve(&root.join("new.md"), Capability::FilesystemWrite)
            .is_ok());
        assert!(policy
            .resolve(&outside.join("new.md"), Capability::FilesystemWrite)
            .is_err());
    }

    #[test]
    fn root_replacement_is_rejected_by_descriptor_identity() {
        let (_tmp, root, _outside) = setup();
        let policy = PathPolicy::new([root.clone()]).unwrap();
        let renamed = root.with_file_name("root-old");
        fs::rename(&root, &renamed).unwrap();
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("ok.md"), "replacement").unwrap();
        let err = policy.open_read(&root.join("ok.md")).unwrap_err();
        assert!(
            err.to_string().contains("root") || err.to_string().contains("replaced"),
            "replaced root must be rejected, got {err:?}"
        );
    }

    #[test]
    fn pinned_parent_does_not_follow_a_replaced_child_directory() {
        let (_tmp, root, outside) = setup();
        let child = root.join("dir");
        fs::create_dir_all(&child).unwrap();
        fs::write(child.join("note.txt"), "inside").unwrap();
        let policy = PathPolicy::new([root.clone()]).unwrap();
        // Resolve and open the parent before the swap.
        let secured = policy.open_write_parent(&child.join("note.txt")).unwrap();
        fs::remove_dir_all(&child).unwrap();
        std::os::unix::fs::symlink(&outside, &child).unwrap();
        // The secured parent still refers to the original (now renamed-away)
        // directory; the target identity check must fail closed, not follow the
        // new symlink. A failure is the required outcome.
        assert!(secured.read_current().is_err() || secured.write_atomic("x", "evil").is_err());
        assert_eq!(
            fs::read_to_string(outside.join("secret.txt")).unwrap(),
            "outside"
        );
    }

    #[test]
    fn write_parent_rejects_symlink_leaf() {
        let (_tmp, root, _outside) = setup();
        let link = root.join("alias.md");
        std::os::unix::fs::symlink(root.join("ok.md"), &link).unwrap();
        let policy = PathPolicy::new([root]).unwrap();
        assert!(policy.open_write_parent(&link).is_err());
    }
}
