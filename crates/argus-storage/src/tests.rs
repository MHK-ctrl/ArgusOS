use crate::documents::{fts_expr, StoredChunk};
use crate::{Db, SCHEMA_VERSION};
use argus_core::ids::now_ms;
use argus_core::ids::Timestamp;
use argus_core::models::{Confidence, DocKind, Document, MemoryKind, Provenance, SearchQuery};

fn temp_folder() -> tempfile::TempDir {
    tempfile::tempdir().expect("tempdir")
}

fn seed_document(db: &Db, folder_id: &str, name: &str, body: &str) -> Document {
    let path = format!("/tmp/argus-test/{name}");
    let doc = Document {
        id: format!("doc_{name}"),
        folder_id: folder_id.to_string(),
        path: path.clone(),
        rel_path: name.to_string(),
        name: name.to_string(),
        ext: "md".into(),
        size: body.len() as u64,
        mtime: now_ms(),
        kind: DocKind::Text,
        indexed_at: Timestamp(now_ms()),
        extract_note: None,
    };
    let chunks = vec![StoredChunk {
        ord: 0,
        text: body.to_string(),
    }];
    db.upsert_document(&doc, &chunks).expect("upsert");
    doc
}

#[test]
fn migrations_are_idempotent_and_set_version() {
    let dir = temp_folder();
    let path = dir.path().join("argus.sqlite3");
    let db = Db::open(&path).expect("open");
    db.migrate().expect("second migrate is a no-op");
    let version: i32 = db
        .with_conn(|conn| {
            let v = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
            Ok(v)
        })
        .expect("read version");
    assert_eq!(version, SCHEMA_VERSION);
}

#[test]
fn folder_document_and_search_roundtrip() {
    let dir = temp_folder();
    let db = Db::open(dir.path().join("argus.sqlite3")).expect("open");
    let folder = db
        .add_folder(dir.path().to_str().unwrap(), "Test")
        .expect("add folder");
    seed_document(
        &db,
        &folder.id,
        "startup-notes.md",
        "We agreed to launch the startup in March after closing the seed round.",
    );
    seed_document(&db, &folder.id, "other.md", "Unrelated grocery list.");

    let hits = db
        .search(
            "launch startup",
            SearchQuery {
                text: String::new(),
                folder_id: Some(folder.id.clone()),
                limit: 20,
            }
            .into(),
        )
        .expect("search");
    assert_eq!(hits.len(), 1, "only the matching document is returned");
    assert_eq!(hits[0].document.name, "startup-notes.md");
    assert!(
        hits[0].excerpt.contains("«launch"),
        "excerpt marks the match: {}",
        hits[0].excerpt
    );
}

#[test]
fn search_falls_back_to_file_names_for_metadata_documents() {
    let dir = temp_folder();
    let db = Db::open(dir.path().join("argus.sqlite3")).expect("open");
    let folder = db
        .add_folder(dir.path().to_str().unwrap(), "Test")
        .expect("add folder");
    let doc = Document {
        id: "doc_pdf".into(),
        folder_id: folder.id.clone(),
        path: "/tmp/argus-test/database-notes.pdf".into(),
        rel_path: "database-notes.pdf".into(),
        name: "database-notes.pdf".into(),
        ext: "pdf".into(),
        size: 100,
        mtime: now_ms(),
        kind: DocKind::Metadata,
        indexed_at: Timestamp(now_ms()),
        extract_note: Some("PDF text extraction is not enabled".into()),
    };
    db.upsert_document(&doc, &[]).expect("upsert");

    let hits = db
        .search(
            "database-notes",
            SearchQuery {
                text: String::new(),
                folder_id: None,
                limit: 10,
            }
            .into(),
        )
        .expect("search");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].document.kind, DocKind::Metadata);
    assert!(
        hits[0].excerpt.is_empty(),
        "no excerpt is invented for metadata-only documents"
    );
}

#[test]
fn search_does_not_treat_input_as_fts_syntax() {
    // A query full of FTS5 operators must be inert, not an error and not a way
    // to widen the search.
    let expr = fts_expr("NEAR(\"secret\" OR *)").expect("tokens survive");
    assert!(expr.starts_with("\"near\""), "tokens are quoted: {expr}");
    assert!(
        !expr.contains("NEAR("),
        "raw operators never reach MATCH: {expr}"
    );
    assert_eq!(fts_expr("!!! ???"), None);

    let dir = temp_folder();
    let db = Db::open(dir.path().join("argus.sqlite3")).expect("open");
    let folder = db
        .add_folder(dir.path().to_str().unwrap(), "Test")
        .expect("add folder");
    seed_document(&db, &folder.id, "notes.md", "A harmless note.");
    let hits = db
        .search(
            "NEAR(\"secret\" OR *)",
            SearchQuery {
                text: String::new(),
                folder_id: None,
                limit: 10,
            }
            .into(),
        )
        .expect("search survives operator input");
    assert!(
        hits.is_empty(),
        "no row claims to match a bogus boolean query"
    );
}

#[test]
fn deleting_a_folder_cascades_documents_and_index() {
    let dir = temp_folder();
    let db = Db::open(dir.path().join("argus.sqlite3")).expect("open");
    let folder = db
        .add_folder(dir.path().to_str().unwrap(), "Test")
        .expect("add folder");
    seed_document(&db, &folder.id, "a.md", "alpha beta gamma");
    assert_eq!(db.document_counts().unwrap().0, 1);

    db.remove_folder(&folder.id).expect("remove folder");
    assert_eq!(db.document_counts().unwrap().0, 0, "documents cascade");
    assert_eq!(db.document_counts().unwrap().2, 0, "chunks cascade");
    let hits = db
        .search(
            "alpha",
            SearchQuery {
                text: String::new(),
                folder_id: None,
                limit: 10,
            }
            .into(),
        )
        .expect("search");
    assert!(hits.is_empty(), "no stale FTS rows survive the cascade");
}

#[test]
fn document_text_is_bounded_and_previewable() {
    let dir = temp_folder();
    let db = Db::open(dir.path().join("argus.sqlite3")).expect("open");
    let folder = db
        .add_folder(dir.path().to_str().unwrap(), "Test")
        .expect("add folder");
    let doc = seed_document(&db, &folder.id, "long.md", &"x".repeat(5000));
    let preview = db.document_text(&doc.id, 100).expect("preview");
    assert!(preview.chars().count() <= 101, "preview is bounded");
    assert!(preview.ends_with('…'), "truncation is visible");
}

#[test]
fn memories_require_provenance_and_keep_confidence() {
    let dir = temp_folder();
    let db = Db::open(dir.path().join("argus.sqlite3")).expect("open");
    let project = db
        .create_project("ArgusOS", "AI-native OS")
        .expect("project");
    let memory = db
        .create_memory(&crate::memory::NewMemory {
            project_id: Some(project.id.clone()),
            kind: MemoryKind::Decision,
            title: "Storage engine".into(),
            body: "Use SQLite with FTS5 for v0.1.".into(),
            provenance: Provenance {
                origin: "user".into(),
                source_ref: None,
                note: Some("typed in project workspace".into()),
            },
            confidence: Confidence::Confirmed,
        })
        .expect("create memory");

    let loaded = db.get_memory(&memory.id).unwrap().expect("memory");
    assert_eq!(loaded.confidence, Confidence::Confirmed);
    assert_eq!(loaded.provenance.origin, "user");

    let found = db.search_memories("FTS5", 10).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(db.list_memories(Some(&project.id), None).unwrap().len(), 1);

    let export = db.export_memories(None).unwrap();
    assert_eq!(export["memories"].as_array().unwrap().len(), 1);
}

#[test]
fn unknown_project_does_not_leak_other_projects_memories() {
    let dir = temp_folder();
    let db = Db::open(dir.path().join("argus.sqlite3")).expect("open");
    let a = db.create_project("A", "").unwrap();
    let b = db.create_project("B", "").unwrap();
    for (project, title) in [(&a, "alpha"), (&b, "beta")] {
        db.create_memory(&crate::memory::NewMemory {
            project_id: Some(project.id.clone()),
            kind: MemoryKind::Note,
            title: title.into(),
            body: title.into(),
            provenance: Provenance {
                origin: "user".into(),
                source_ref: None,
                note: None,
            },
            confidence: Confidence::Confirmed,
        })
        .unwrap();
    }
    let memories_a = db.list_memories(Some(&a.id), None).unwrap();
    assert_eq!(memories_a.len(), 1);
    assert_eq!(memories_a[0].title, "alpha");
}

#[test]
fn activity_log_is_filterable_and_exportable() {
    use argus_core::models::{ActivityKind, ActivityStatus};
    let dir = temp_folder();
    let db = Db::open(dir.path().join("argus.sqlite3")).expect("open");
    for kind in [
        ActivityKind::Search,
        ActivityKind::Chat,
        ActivityKind::Search,
    ] {
        db.record_activity(&crate::activity::NewActivity {
            kind,
            actor: "user".into(),
            summary: "did a thing".into(),
            detail: serde_json::json!({"ok": true}),
            status: ActivityStatus::Ok,
            redacted: false,
        })
        .unwrap();
    }
    assert_eq!(db.count_activity(None).unwrap(), 3);
    assert_eq!(db.count_activity(Some(ActivityKind::Search)).unwrap(), 2);
    let exported = db.export_activity(10).unwrap();
    assert_eq!(exported.lines().count(), 3);
}

#[test]
fn proposals_are_pending_until_resolved() {
    use argus_core::models::ProposalStatus;
    let dir = temp_folder();
    let db = Db::open(dir.path().join("argus.sqlite3")).expect("open");
    let proposal = db.create_proposal(None, "/tmp/x.md", "old", "new").unwrap();
    assert_eq!(proposal.status, ProposalStatus::Pending);
    assert_eq!(
        db.list_proposals(Some(ProposalStatus::Pending))
            .unwrap()
            .len(),
        1
    );
    db.set_proposal_status(&proposal.id, ProposalStatus::Applied)
        .unwrap();
    assert_eq!(
        db.list_proposals(Some(ProposalStatus::Pending))
            .unwrap()
            .len(),
        0
    );
}

#[test]
fn retention_preview_and_delete_are_bounded_to_old_conversations() {
    let dir = temp_folder();
    let db = Db::open(dir.path().join("argus.sqlite3")).expect("open");
    let old = db.create_conversation(None, "old thread").unwrap();
    let recent = db.create_conversation(None, "recent thread").unwrap();
    db.append_message(crate::NewMessage {
        conversation_id: &old.id,
        role: argus_core::models::Role::User,
        content: "old",
        model_id: None,
        provider_id: None,
        context_refs: &[],
        error: None,
    })
    .unwrap();

    // Backdate only the old conversation by 90 days.
    let ninety_days = 90 * 86_400_000_i64;
    db.with_conn(|conn| {
        conn.execute(
            "UPDATE conversations SET updated_at = updated_at - ?1 WHERE id = ?2",
            rusqlite::params![ninety_days, old.id],
        )?;
        Ok(())
    })
    .unwrap();

    assert_eq!(db.count_prunable_conversations(30).unwrap(), 1);
    assert_eq!(db.count_prunable_conversations(120).unwrap(), 0);

    let removed = db.prune_conversations(30).unwrap();
    assert_eq!(removed, 1);
    assert!(db.get_conversation(&old.id).unwrap().is_none());
    assert!(db.get_conversation(&recent.id).unwrap().is_some());
    assert!(
        db.list_messages(&old.id).unwrap().is_empty(),
        "messages cascade"
    );
}

#[test]
fn v1_database_upgrades_to_v2_without_data_loss() {
    let dir = temp_folder();
    let db = Db::open(dir.path().join("argus.sqlite3")).expect("open");
    let folder = db.add_folder(dir.path().to_str().unwrap(), "Kept").unwrap();
    seed_document(&db, &folder.id, "keep.md", "content that must survive");

    // Simulate a v0.1 database: remove the v2 table and set user_version back.
    db.with_conn(|conn| {
        conn.execute_batch("DROP TABLE approvals; PRAGMA user_version = 1;")?;
        Ok(())
    })
    .unwrap();
    drop(db);

    let upgraded = Db::open(dir.path().join("argus.sqlite3")).expect("reopen migrates");
    assert_eq!(upgraded.list_folders().unwrap().len(), 1, "folders survive");
    let hits = upgraded
        .search(
            "survive",
            argus_core::models::SearchQuery {
                text: String::new(),
                folder_id: None,
                limit: 10,
            }
            .into(),
        )
        .unwrap();
    assert_eq!(hits.len(), 1, "index survives the migration");
    // The new table exists and is usable.
    assert!(upgraded.list_approvals(0).unwrap().is_empty());
}
