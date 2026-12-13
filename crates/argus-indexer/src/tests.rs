use crate::{index_folder, CancelToken};
use argus_core::config::IndexingConfig;
use argus_storage::Db;
use std::fs;
use std::path::Path;

fn setup() -> (tempfile::TempDir, Db, argus_core::models::Folder) {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("corpus");
    fs::create_dir_all(root.join("notes")).unwrap();
    fs::create_dir_all(root.join("node_modules/pkg")).unwrap();
    fs::create_dir_all(root.join(".hidden")).unwrap();
    fs::write(
        root.join("notes/launch.md"),
        "Launch plan: ship the beta in March.",
    )
    .unwrap();
    fs::write(
        root.join("notes/db.md"),
        "Database decision: SQLite with FTS5.",
    )
    .unwrap();
    fs::write(
        root.join("node_modules/pkg/index.js"),
        "should never be indexed",
    )
    .unwrap();
    fs::write(root.join(".hidden/top-secret.md"), "hidden folder content").unwrap();
    fs::write(root.join(".env"), "OPENAI_API_KEY=sk-should-not-leak").unwrap();
    fs::write(root.join("manual.pdf"), "%PDF-1.4 fake").unwrap();

    let db = Db::open(tmp.path().join("argus.sqlite3")).unwrap();
    let folder = db.add_folder(root.to_str().unwrap(), "Corpus").unwrap();
    (tmp, db, folder)
}

fn index(db: &Db, folder: &argus_core::models::Folder) -> argus_core::models::IndexReport {
    index_folder(
        db,
        folder,
        &IndexingConfig::default(),
        &CancelToken::new(),
        &mut |_progress| {},
    )
    .expect("index")
}

#[test]
fn indexes_text_and_skips_dependencies_and_hidden_and_secrets() {
    let (_tmp, db, folder) = setup();
    let report = index(&db, &folder);
    assert_eq!(report.added, 3, "two notes + one pdf: {report:?}");
    assert!(
        report.skipped >= 3,
        "skips node_modules, hidden dir and .env: {report:?}"
    );

    let names: Vec<String> = db
        .recent_documents(50)
        .unwrap()
        .into_iter()
        .map(|d| d.name)
        .collect();
    assert!(names.contains(&"launch.md".to_string()));
    assert!(
        !names.contains(&"index.js".to_string()),
        "node_modules must not be indexed"
    );
    assert!(
        !names.contains(&"top-secret.md".to_string()),
        "hidden dirs are skipped by default"
    );
    assert!(
        !names.contains(&".env".to_string()),
        "credentials are never indexed"
    );

    // Content of the secret must not appear anywhere in the index.
    let hits = db
        .search(
            "sk-should-not-leak",
            argus_core::models::SearchQuery {
                text: String::new(),
                folder_id: None,
                limit: 10,
            }
            .into(),
        )
        .unwrap();
    assert!(hits.is_empty(), "secret content is absent from the index");
}

#[test]
fn second_run_is_incremental() {
    let (_tmp, db, folder) = setup();
    index(&db, &folder);
    let second = index(&db, &folder);
    assert_eq!(second.added, 0);
    assert_eq!(second.updated, 0);
    assert!(
        second.unchanged >= 3,
        "unchanged files are not re-read: {second:?}"
    );
    assert_eq!(second.bytes_read, 0, "no content is re-read");
}

#[test]
fn changed_file_is_reindexed_and_old_content_gone() {
    let (_tmp, db, folder) = setup();
    index(&db, &folder);
    let path = Path::new(&folder.path).join("notes/launch.md");
    // Ensure a different mtime even on coarse filesystems.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    fs::write(&path, "Cancelled: we are not launching in March.").unwrap();
    let report = index(&db, &folder);
    assert_eq!(report.updated, 1, "{report:?}");

    let q = |text: &str| {
        db.search(
            text,
            argus_core::models::SearchQuery {
                text: String::new(),
                folder_id: None,
                limit: 10,
            }
            .into(),
        )
        .unwrap()
    };
    assert!(q("Cancelled").len() == 1);
    assert!(q("ship beta").is_empty(), "stale chunk text is removed");
}

#[test]
fn deleted_file_leaves_the_index() {
    let (_tmp, db, folder) = setup();
    index(&db, &folder);
    fs::remove_file(Path::new(&folder.path).join("notes/db.md")).unwrap();
    let report = index(&db, &folder);
    assert_eq!(report.removed, 1, "{report:?}");
    let hits = db
        .search(
            "SQLite",
            argus_core::models::SearchQuery {
                text: String::new(),
                folder_id: None,
                limit: 10,
            }
            .into(),
        )
        .unwrap();
    assert!(hits.is_empty());
}

#[test]
fn pdf_is_metadata_only_with_a_reason() {
    let (_tmp, db, folder) = setup();
    index(&db, &folder);
    let doc = db
        .recent_documents(50)
        .unwrap()
        .into_iter()
        .find(|d| d.name == "manual.pdf")
        .expect("pdf recorded");
    assert_eq!(doc.kind, argus_core::models::DocKind::Metadata);
    assert!(doc
        .extract_note
        .as_deref()
        .unwrap_or_default()
        .contains("PDF"));
}

#[test]
fn cancellation_stops_without_corrupting_the_index() {
    let (_tmp, db, folder) = setup();
    let token = CancelToken::new();
    token.cancel();
    let report = index_folder(
        &db,
        &folder,
        &IndexingConfig::default(),
        &token,
        &mut |_progress| {},
    )
    .unwrap();
    assert_eq!(report.added, 0);
    let hits = db
        .search(
            "Launch",
            argus_core::models::SearchQuery {
                text: String::new(),
                folder_id: None,
                limit: 10,
            }
            .into(),
        )
        .unwrap();
    assert!(hits.is_empty(), "nothing was committed before cancellation");
}

#[test]
fn progress_is_reported_and_never_exceeds_the_final_count() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("many");
    fs::create_dir_all(&root).unwrap();
    for i in 0..130 {
        fs::write(
            root.join(format!("file-{i:03}.md")),
            format!("note {i} about launch"),
        )
        .unwrap();
    }
    let db = Db::open(tmp.path().join("argus.sqlite3")).unwrap();
    let folder = db.add_folder(root.to_str().unwrap(), "Many").unwrap();

    let mut snapshots = Vec::new();
    let report = index_folder(
        &db,
        &folder,
        &IndexingConfig::default(),
        &CancelToken::new(),
        &mut |progress| snapshots.push(progress),
    )
    .unwrap();

    assert!(
        !snapshots.is_empty(),
        "progress must be reported for 130 files"
    );
    assert!(
        snapshots.iter().any(|p| p.scanned >= 100),
        "a mid-run snapshot is emitted: {snapshots:?}"
    );
    assert!(
        snapshots.iter().all(|p| p.scanned <= report.scanned),
        "progress never exceeds the final count"
    );
    assert_eq!(snapshots.last().unwrap().added, 100);
}
