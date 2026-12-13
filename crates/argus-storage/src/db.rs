use argus_core::error::{ArgusError, Result};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

/// Current schema version. Bump together with a new migration arm.
pub const SCHEMA_VERSION: i32 = 2;

/// The single handle to the on-disk database.
///
/// `Mutex<Connection>` keeps the public API `Send + Sync` without pulling in a
/// connection pool: ArgusOS has one writer (the indexer) and short reads.
pub struct Db {
    conn: Mutex<Connection>,
    path: PathBuf,
}

impl Db {
    /// Open (or create) the database at `path`.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(&path)?;
        Self::prepare(&conn)?;
        let db = Self {
            conn: Mutex::new(conn),
            path,
        };
        db.migrate()?;
        Ok(db)
    }

    /// In-memory database for tests. Same migrations as production.
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        Self::prepare(&conn)?;
        let db = Self {
            conn: Mutex::new(conn),
            path: PathBuf::from(":memory:"),
        };
        db.migrate()?;
        Ok(db)
    }

    fn prepare(conn: &Connection) -> Result<()> {
        conn.busy_timeout(Duration::from_secs(5))?;
        // Foreign keys are off by default in SQLite; cascade deletes are part
        // of the schema contract (folder -> documents -> chunks).
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Run any pending migrations inside a transaction.
    pub fn migrate(&self) -> Result<()> {
        let mut conn = self.conn.lock().expect("db mutex poisoned");
        let current: i32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if current >= SCHEMA_VERSION {
            return Ok(());
        }
        let tx = conn.transaction()?;
        if current < 1 {
            tx.execute_batch(MIGRATION_1)?;
        }
        if current < 2 {
            tx.execute_batch(MIGRATION_2)?;
        }
        tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        tx.commit()?;
        Ok(())
    }

    pub(crate) fn with_conn<T>(&self, f: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
        let conn = self
            .conn
            .lock()
            .map_err(|_| ArgusError::Storage("db mutex poisoned".into()))?;
        f(&conn)
    }

    pub(crate) fn with_conn_mut<T>(
        &self,
        f: impl FnOnce(&mut Connection) -> Result<T>,
    ) -> Result<T> {
        let mut conn = self
            .conn
            .lock()
            .map_err(|_| ArgusError::Storage("db mutex poisoned".into()))?;
        f(&mut conn)
    }

    /// Approximate on-disk size (database + WAL).
    pub fn size_bytes(&self) -> u64 {
        let mut total = 0;
        for suffix in ["", "-wal", "-shm"] {
            let candidate = PathBuf::from(format!("{}{suffix}", self.path.display()));
            if let Ok(meta) = std::fs::metadata(candidate) {
                total += meta.len();
            }
        }
        total
    }
}

/// v2: pending approvals must survive a process restart (the CLI, the desktop
/// app and a crash all create new processes). Additive only.
const MIGRATION_2: &str = r#"
CREATE TABLE approvals (
    id          TEXT PRIMARY KEY,
    agent_id    TEXT NOT NULL,
    capability  TEXT NOT NULL,
    resource    TEXT NOT NULL,
    reason      TEXT NOT NULL,
    created_at  INTEGER NOT NULL,
    expires_at  INTEGER NOT NULL
);
CREATE INDEX approvals_expiry_idx ON approvals(expires_at);
"#;

const MIGRATION_1: &str = r#"
CREATE TABLE folders (
    id            TEXT PRIMARY KEY,
    path          TEXT NOT NULL UNIQUE,
    label         TEXT NOT NULL,
    enabled       INTEGER NOT NULL DEFAULT 1,
    created_at    INTEGER NOT NULL,
    last_indexed_at INTEGER
);

CREATE TABLE documents (
    id            TEXT PRIMARY KEY,
    folder_id     TEXT NOT NULL REFERENCES folders(id) ON DELETE CASCADE,
    path          TEXT NOT NULL,
    rel_path      TEXT NOT NULL,
    name          TEXT NOT NULL,
    ext           TEXT NOT NULL DEFAULT '',
    size          INTEGER NOT NULL,
    mtime         INTEGER NOT NULL,
    kind          TEXT NOT NULL,
    indexed_at    INTEGER NOT NULL,
    extract_note  TEXT,
    UNIQUE(path)
);
CREATE INDEX documents_folder_idx ON documents(folder_id);
CREATE INDEX documents_name_idx ON documents(name);

CREATE TABLE chunks (
    id          INTEGER PRIMARY KEY,
    document_id TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    ord         INTEGER NOT NULL,
    text        TEXT NOT NULL
);
CREATE INDEX chunks_document_idx ON chunks(document_id);

-- External-content FTS5 over the `text` column only. `chunks` stays the source
-- of truth; the FTS table is an index that can be rebuilt at any time.
CREATE VIRTUAL TABLE chunks_fts USING fts5(
    text,
    content='chunks',
    content_rowid='id',
    tokenize='unicode61 remove_diacritics 2'
);
CREATE TRIGGER chunks_ai AFTER INSERT ON chunks BEGIN
    INSERT INTO chunks_fts(rowid, text) VALUES (new.id, new.text);
END;
CREATE TRIGGER chunks_ad AFTER DELETE ON chunks BEGIN
    INSERT INTO chunks_fts(chunks_fts, rowid, text) VALUES ('delete', old.id, old.text);
END;
CREATE TRIGGER chunks_au AFTER UPDATE ON chunks BEGIN
    INSERT INTO chunks_fts(chunks_fts, rowid, text) VALUES ('delete', old.id, old.text);
    INSERT INTO chunks_fts(rowid, text) VALUES (new.id, new.text);
END;

CREATE TABLE projects (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);

CREATE TABLE project_folders (
    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    folder_id  TEXT NOT NULL REFERENCES folders(id) ON DELETE CASCADE,
    PRIMARY KEY (project_id, folder_id)
);

CREATE TABLE memories (
    id          TEXT PRIMARY KEY,
    project_id  TEXT REFERENCES projects(id) ON DELETE SET NULL,
    kind        TEXT NOT NULL,
    title       TEXT NOT NULL,
    body        TEXT NOT NULL,
    origin      TEXT NOT NULL,
    source_ref  TEXT,
    note        TEXT,
    confidence  TEXT NOT NULL,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);
CREATE INDEX memories_project_idx ON memories(project_id);

CREATE TABLE conversations (
    id          TEXT PRIMARY KEY,
    project_id  TEXT REFERENCES projects(id) ON DELETE SET NULL,
    title       TEXT NOT NULL,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL,
    model_id    TEXT
);

CREATE TABLE messages (
    id              TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    role            TEXT NOT NULL,
    content         TEXT NOT NULL,
    created_at      INTEGER NOT NULL,
    model_id        TEXT,
    provider_id     TEXT,
    context_refs    TEXT NOT NULL DEFAULT '[]',
    error           TEXT
);
CREATE INDEX messages_conversation_idx ON messages(conversation_id, created_at);

CREATE TABLE activity (
    id       TEXT PRIMARY KEY,
    ts       INTEGER NOT NULL,
    kind     TEXT NOT NULL,
    actor    TEXT NOT NULL,
    summary  TEXT NOT NULL,
    detail   TEXT NOT NULL DEFAULT '{}',
    status   TEXT NOT NULL,
    redacted INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX activity_ts_idx ON activity(ts DESC);
CREATE INDEX activity_kind_idx ON activity(kind, ts DESC);

CREATE TABLE providers (
    id            TEXT PRIMARY KEY,
    label         TEXT NOT NULL,
    kind          TEXT NOT NULL,
    base_url      TEXT,
    models        TEXT NOT NULL DEFAULT '[]',
    default_model TEXT,
    enabled       INTEGER NOT NULL DEFAULT 1,
    added_at      INTEGER NOT NULL
);

CREATE TABLE grants (
    id         TEXT PRIMARY KEY,
    agent_id   TEXT NOT NULL,
    capability TEXT NOT NULL,
    scope      TEXT NOT NULL,
    granted_at INTEGER NOT NULL,
    expires_at INTEGER,
    note       TEXT NOT NULL DEFAULT ''
);
CREATE INDEX grants_agent_idx ON grants(agent_id, capability);

CREATE TABLE proposals (
    id         TEXT PRIMARY KEY,
    run_id     TEXT,
    path       TEXT NOT NULL,
    before     TEXT NOT NULL,
    after      TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    status     TEXT NOT NULL
);

CREATE TABLE agent_runs (
    id          TEXT PRIMARY KEY,
    agent_id    TEXT NOT NULL,
    task        TEXT NOT NULL,
    status      TEXT NOT NULL,
    started_at  INTEGER NOT NULL,
    finished_at INTEGER,
    error       TEXT,
    result      TEXT
);
CREATE INDEX agent_runs_started_idx ON agent_runs(started_at DESC);
"#;
