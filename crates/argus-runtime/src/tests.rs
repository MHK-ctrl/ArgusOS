use crate::{ArgusEvent, ArgusService, ChatStart, EventSink, NullSink};
use argus_core::models::{ActivityKind, Confidence, MemoryKind, ProposalStatus};
use argus_core::permissions::{Capability, PermissionRequest};
use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::sync::Mutex;
use std::time::{Duration, Instant};

fn service() -> (tempfile::TempDir, Arc<ArgusService>) {
    let tmp = tempfile::tempdir().unwrap();
    let service = ArgusService::open(tmp.path().join("home")).expect("open service");
    (tmp, service)
}

fn seed(service: &Arc<ArgusService>, tmp: &tempfile::TempDir) -> argus_core::models::Folder {
    let root = tmp.path().join("work");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("decision.md"),
        "We decided to use SQLite with FTS5 for the MVP.",
    )
    .unwrap();
    let folder = service.add_folder(root.to_str().unwrap(), "Work").unwrap();
    service
        .index_folder(&folder.id, Arc::new(NullSink))
        .unwrap();
    folder
}

#[test]
fn service_boots_with_a_mock_provider_and_reports_status() {
    let (_tmp, service) = service();
    let status = service.status().unwrap();
    assert_eq!(status.providers, 1);
    assert!(service.list_providers().unwrap()[0].is_local);
    assert_eq!(
        status.routing_policy,
        argus_core::models::RoutingPolicy::LocalOnly
    );
    assert!(service.doctor().unwrap().iter().all(|c| !c.name.is_empty()));
}

#[test]
fn indexing_and_searching_through_the_service_works() {
    let (tmp, service) = service();
    let folder = seed(&service, &tmp);
    assert_eq!(service.list_folders().unwrap().len(), 1);
    let hits = service.search("SQLite", None, 10).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].document.name, "decision.md");
    assert_eq!(hits[0].document.folder_id, folder.id);
    let text = service.document_text(&hits[0].document.id).unwrap();
    assert!(text.contains("FTS5"));
}

#[test]
fn chat_persists_both_messages_and_cites_sources() {
    let (tmp, service) = service();
    seed(&service, &tmp);
    let text = service.chat_blocking(ChatStart {
        conversation_id: None,
        project_id: None,
        provider_id: None,
        model: None,
        message: "What did we decide about SQLite?".into(),
        include_context: true,
        folder_scope: None,
        system_prompt: None,
    });
    let text = text.expect("chat succeeds with the mock provider");
    assert!(text.contains("Mock provider"));

    let conversations = service.list_conversations(None, 10).unwrap();
    assert_eq!(conversations.len(), 1);
    let messages = service.messages(&conversations[0].id).unwrap();
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].role, argus_core::models::Role::User);
    assert_eq!(messages[1].role, argus_core::models::Role::Assistant);
    assert!(
        messages[0]
            .context_refs
            .iter()
            .any(|r| r.reference.ends_with("decision.md")),
        "the user message records which files were used: {:?}",
        messages[0].context_refs
    );
    assert_eq!(messages[1].model_id.as_deref(), Some("mock-echo"));
}

#[test]
fn memory_is_retrievable_by_the_next_session() {
    let (_tmp, service) = service();
    let project = service.create_project("ArgusOS", "AI-native OS").unwrap();
    service
        .create_memory(crate::service::NewMemoryInput {
            project_id: Some(project.id.clone()),
            kind: MemoryKind::Decision,
            title: "Storage".into(),
            body: "Use SQLite + FTS5 for v0.1".into(),
            confidence: Some(Confidence::Confirmed),
            source_ref: None,
            note: None,
            origin: Some("user".into()),
        })
        .unwrap();

    // Re-open the same data dir: the memory must survive and be injected into
    // the context bundle.
    let reopened = ArgusService::open(service.data_dir().parent().unwrap().join("home")).unwrap();
    let memories = reopened.list_memories(Some(&project.id), None).unwrap();
    assert_eq!(memories.len(), 1);
    let context = reopened
        .preview_context("storage", Some(&project.id))
        .unwrap();
    assert!(context.prompt.contains("SQLite + FTS5"));
    assert!(context
        .refs
        .iter()
        .any(|r| r.kind == argus_core::models::ContextKind::Memory));
}

#[test]
fn agent_cannot_read_outside_approved_folders() {
    let (tmp, service) = service();
    seed(&service, &tmp);
    let outside = tmp.path().join("private.txt");
    fs::write(&outside, "id_rsa content").unwrap();

    let outcome = service
        .agent_read_file("research", outside.to_str().unwrap())
        .unwrap();
    match outcome {
        crate::ToolOutcome::Denied { reason } => {
            assert!(reason.contains("outside"), "got {reason}")
        }
        other => panic!("expected denial, got {other:?}"),
    }

    // And the denial is auditable.
    let denials = service
        .list_activity(Some(ActivityKind::Permission), 20, 0)
        .unwrap();
    assert!(denials
        .iter()
        .any(|a| a.status == argus_core::models::ActivityStatus::Denied));
}

#[test]
fn write_proposals_require_explicit_approval() {
    let (tmp, service) = service();
    let folder = seed(&service, &tmp);
    let target = std::path::Path::new(&folder.path).join("notes.md");
    fs::write(&target, "old content").unwrap();

    let proposal = service
        .propose_write("coding", target.to_str().unwrap(), "new content")
        .unwrap();
    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        "old content",
        "nothing written yet"
    );
    assert_eq!(proposal.status, ProposalStatus::Pending);

    service.apply_proposal(&proposal.id).unwrap();
    assert_eq!(fs::read_to_string(&target).unwrap(), "new content");
    assert_eq!(
        service
            .list_proposals(Some(ProposalStatus::Pending))
            .unwrap()
            .len(),
        0
    );

    // Applying twice is refused rather than re-writing.
    assert!(service.apply_proposal(&proposal.id).is_err());
}

#[test]
fn permission_broker_denies_traversal_and_asks_for_network() {
    let (tmp, service) = service();
    let folder = seed(&service, &tmp);
    let sneaky = format!("{}/../private.txt", folder.path);
    let decision = service
        .request_permission(PermissionRequest {
            agent_id: "research".into(),
            capability: Capability::FilesystemRead,
            resource: sneaky,
            reason: "test".into(),
        })
        .unwrap();
    assert!(
        matches!(decision, argus_core::permissions::Decision::Deny { .. }),
        "{decision:?}"
    );

    let network = service
        .request_permission(PermissionRequest {
            agent_id: "research".into(),
            capability: Capability::NetworkAccess,
            resource: "https://example.com".into(),
            reason: "test".into(),
        })
        .unwrap();
    assert!(matches!(
        network,
        argus_core::permissions::Decision::NeedsApproval { .. }
    ));
}

#[test]
fn provider_routing_is_local_only_by_default() {
    let (_tmp, service) = service();
    let added = service
        .add_provider(crate::service::ProviderInput {
            id: Some("cloud".into()),
            label: "Cloud".into(),
            kind: argus_core::models::ProviderKind::OpenAiCompatible,
            base_url: Some("https://api.example.com/v1".into()),
            models: vec!["m".into()],
            // Deliberately no credential: unit tests must not write to the
            // developer's real Keychain.
            api_key: None,
        })
        .unwrap();
    assert!(!added.is_local);

    let err = service
        .chat_blocking(ChatStart {
            conversation_id: None,
            project_id: None,
            provider_id: Some("cloud".into()),
            model: Some("m".into()),
            message: "hello".into(),
            include_context: false,
            folder_scope: None,
            system_prompt: None,
        })
        .unwrap_err();
    let text = err.to_string();
    assert!(
        text.contains("local-only"),
        "cloud must be blocked by default: {text}"
    );

    // Errors never echo a credential-shaped value, and the activity export is
    // redacted (the redaction itself is unit-tested in argus-security).
    assert!(!text.contains("sk-"));
    let activity = service.export_activity(50).unwrap();
    assert!(!activity.contains("sk-"));
}

#[test]
fn proposal_is_rejected_if_the_file_changed_after_review() {
    let (tmp, service) = service();
    let folder = seed(&service, &tmp);
    let target = std::path::Path::new(&folder.path).join("notes.md");
    fs::write(&target, "old content").unwrap();

    let proposal = service
        .propose_write("coding", target.to_str().unwrap(), "approved content")
        .unwrap();

    // Someone (or something) edits the file between proposal and approval.
    fs::write(&target, "surprise content").unwrap();
    let err = service.apply_proposal(&proposal.id).unwrap_err();
    assert!(err.to_string().contains("changed"), "{err}");
    assert_eq!(fs::read_to_string(&target).unwrap(), "surprise content");
    assert_eq!(
        service
            .list_proposals(Some(ProposalStatus::Pending))
            .unwrap()
            .len(),
        1,
        "the proposal stays pending so the user can reject it"
    );
}

#[cfg(unix)]
#[test]
fn proposal_cannot_be_redirected_by_a_preexisting_temp_symlink() {
    let (tmp, service) = service();
    let folder = seed(&service, &tmp);
    let target = std::path::Path::new(&folder.path).join("notes.md");
    fs::write(&target, "old content").unwrap();
    let outside = tmp.path().join("outside.txt");
    fs::write(&outside, "untouched").unwrap();

    let proposal = service
        .propose_write("coding", target.to_str().unwrap(), "new content")
        .unwrap();

    // Predict the temporary path used by apply_proposal and plant a symlink.
    let tmp_path = target.with_file_name(format!(".notes.md.argus-tmp-{}", proposal.id));
    std::os::unix::fs::symlink(&outside, &tmp_path).unwrap();

    let err = service.apply_proposal(&proposal.id).unwrap_err();
    assert!(err.to_string().contains("temporary"), "{err}");
    assert_eq!(fs::read_to_string(&outside).unwrap(), "untouched");
    assert_eq!(fs::read_to_string(&target).unwrap(), "old content");
}

#[cfg(unix)]
#[test]
fn proposal_refuses_a_symlink_target() {
    let (tmp, service) = service();
    let folder = seed(&service, &tmp);
    let outside = tmp.path().join("outside.txt");
    fs::write(&outside, "outside").unwrap();
    let link = std::path::Path::new(&folder.path).join("link.md");
    std::os::unix::fs::symlink(&outside, &link).unwrap();

    // A proposal for the link path is either refused at creation (canonical
    // resolve maps it outside) or at apply (symlink target). Either way, the
    // outside file must never change.
    let created = service.propose_write("coding", link.to_str().unwrap(), "hijacked");
    if let Ok(proposal) = created {
        let _ = service.apply_proposal(&proposal.id);
    }
    assert_eq!(fs::read_to_string(&outside).unwrap(), "outside");
}

fn approve_read(service: &std::sync::Arc<ArgusService>, agent: &str, path: &str) -> String {
    let decision = service
        .request_permission(argus_core::permissions::PermissionRequest {
            agent_id: agent.into(),
            capability: argus_core::permissions::Capability::FilesystemRead,
            resource: path.into(),
            reason: "test".into(),
        })
        .unwrap();
    match decision {
        argus_core::permissions::Decision::NeedsApproval { request_id, .. } => request_id,
        other => panic!("expected an approval request, got {other:?}"),
    }
}

#[test]
fn approval_is_one_shot_and_tied_to_the_exact_path() {
    let (tmp, service) = service();
    let folder = seed(&service, &tmp);
    let inside = std::path::Path::new(&folder.path).join("decision.md");
    let other = std::path::Path::new(&folder.path).join("launch.md");
    std::fs::write(&other, "another file").unwrap();

    // No grant yet: the broker asks for approval instead of silently allowing.
    let denied = service
        .agent_read_file("research", inside.to_str().unwrap())
        .unwrap();
    assert!(
        matches!(&denied, crate::ToolOutcome::Denied { reason } if reason.contains("approve")),
        "{denied:?}"
    );

    let request_id = approve_read(&service, "research", inside.to_str().unwrap());
    service.resolve_permission(&request_id, true).unwrap();

    match service
        .agent_read_file("research", inside.to_str().unwrap())
        .unwrap()
    {
        crate::ToolOutcome::Allowed { content, .. } => assert!(content.contains("SQLite")),
        other => panic!("expected an allowed read, got {other:?}"),
    }

    // The approval covered this one read. A second read needs a new approval.
    let second = service
        .agent_read_file("research", inside.to_str().unwrap())
        .unwrap();
    assert!(
        matches!(second, crate::ToolOutcome::Denied { .. }),
        "{second:?}"
    );

    // And it never covered a different file.
    let other_read = service
        .agent_read_file("research", other.to_str().unwrap())
        .unwrap();
    assert!(
        matches!(other_read, crate::ToolOutcome::Denied { .. }),
        "{other_read:?}"
    );
}

#[test]
fn denial_and_expiry_leave_access_closed() {
    let (tmp, service) = service();
    let folder = seed(&service, &tmp);
    let inside = std::path::Path::new(&folder.path).join("decision.md");

    let request_id = approve_read(&service, "research", inside.to_str().unwrap());
    service.resolve_permission(&request_id, false).unwrap();
    let after_deny = service
        .agent_read_file("research", inside.to_str().unwrap())
        .unwrap();
    assert!(matches!(after_deny, crate::ToolOutcome::Denied { .. }));

    // Insert an already-expired grant directly: it must not authorize a read.
    let expired = argus_core::ids::now_ms() - 1000;
    service
        .db()
        .add_grant(
            "research",
            argus_core::permissions::Capability::FilesystemRead,
            inside.to_str().unwrap(),
            "one-shot approval",
            Some(expired),
        )
        .unwrap();
    let after_expiry = service
        .agent_read_file("research", inside.to_str().unwrap())
        .unwrap();
    assert!(
        matches!(after_expiry, crate::ToolOutcome::Denied { .. }),
        "{after_expiry:?}"
    );
}

#[test]
fn resolving_an_unknown_or_reused_approval_is_an_error() {
    let (_tmp, service) = service();
    assert!(service
        .resolve_permission("apr_does_not_exist", true)
        .is_err());
}

// ---------------------------------------------------------------- lifecycle

#[test]
fn cancellation_before_the_run_starts_is_persisted() {
    let (_tmp, service) = service();
    let agent = crate::builtin_agents()
        .into_iter()
        .find(|agent| agent.id == "research")
        .unwrap();
    let run = service.db().create_run("research", "task").unwrap();
    let token = Arc::new(AtomicBool::new(true));

    let finished =
        service.execute_agent_run(run, agent, "task".into(), None, Arc::new(NullSink), token);
    assert_eq!(finished.status, argus_core::models::RunStatus::Cancelled);
    assert!(finished.result.is_none());
    let persisted = service.list_runs(5).unwrap();
    assert!(persisted
        .iter()
        .any(|r| r.status == argus_core::models::RunStatus::Cancelled));
}

struct CancelOnFirstDelta {
    flag: Arc<AtomicBool>,
}

impl EventSink for CancelOnFirstDelta {
    fn emit(&self, event: &ArgusEvent) {
        if matches!(event, ArgusEvent::ChatDelta { .. }) {
            self.flag.store(true, Ordering::SeqCst);
        }
    }
}

#[test]
fn cancellation_during_streaming_stops_the_run_without_saving_output() {
    let (_tmp, service) = service();
    let agent = crate::builtin_agents()
        .into_iter()
        .find(|agent| agent.id == "research")
        .unwrap();
    let run = service.db().create_run("research", "task").unwrap();
    let token = Arc::new(AtomicBool::new(false));
    let sink = Arc::new(CancelOnFirstDelta {
        flag: Arc::clone(&token),
    });

    let finished = service.execute_agent_run(run, agent, "task".into(), None, sink, token);
    assert_eq!(finished.status, argus_core::models::RunStatus::Cancelled);
    assert!(
        finished.result.is_none(),
        "partial output is not presented as an answer"
    );
    assert_eq!(finished.error.as_deref(), Some("cancelled by user"));
}

#[test]
fn cancel_after_completion_is_a_noop_and_slots_are_cleaned_up() {
    let (_tmp, service) = service();
    let run = service
        .run_agent("research", "summarise", None, Arc::new(NullSink))
        .unwrap();
    assert_eq!(run.status, argus_core::models::RunStatus::Completed);
    assert!(
        !service.cancel_run(&run.id),
        "a finished run cannot be cancelled"
    );
    assert_eq!(
        service.debug_active_runs(),
        0,
        "run cancellation state is cleaned up"
    );
    assert!(
        !service.cancel_run(&run.id),
        "repeated cancellation stays a no-op"
    );
}

#[test]
fn chat_cancellation_state_is_removed_after_the_turn() {
    struct Signal {
        seen: Mutex<bool>,
    }
    impl EventSink for Signal {
        fn emit(&self, event: &ArgusEvent) {
            if matches!(
                event,
                ArgusEvent::ChatCompleted { .. }
                    | ArgusEvent::ChatFailed { .. }
                    | ArgusEvent::ChatCancelled { .. }
            ) {
                *self.seen.lock().unwrap() = true;
            }
        }
    }

    let (_tmp, service) = service();
    let signal = Arc::new(Signal {
        seen: Mutex::new(false),
    });
    let ack = service
        .start_chat(
            ChatStart {
                conversation_id: None,
                project_id: None,
                provider_id: None,
                model: None,
                message: "hello".into(),
                include_context: false,
                folder_scope: None,
                system_prompt: None,
            },
            signal.clone(),
        )
        .unwrap();

    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline && !*signal.seen.lock().unwrap() {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(*signal.seen.lock().unwrap(), "the turn did not complete");
    assert_eq!(
        service.debug_active_chats(),
        0,
        "chat cancel state is cleaned up"
    );
    assert!(!service.cancel_chat(&ack.conversation_id));
}

#[test]
fn retention_requires_a_preview_and_a_valid_window() {
    let (_tmp, service) = service();
    assert!(
        service.preview_retention(0).is_err(),
        "zero days must be refused"
    );
    assert!(service.apply_retention(0).is_err());
    assert_eq!(service.preview_retention(30).unwrap(), 0);
    assert_eq!(service.apply_retention(30).unwrap(), 0);
}

#[test]
fn approvals_survive_a_process_restart() {
    let (tmp, service) = service();
    let folder = seed(&service, &tmp);
    let inside = std::path::Path::new(&folder.path).join("decision.md");

    let request_id = approve_read(&service, "research", inside.to_str().unwrap());
    drop(service);

    // A new process (the CLI, or the app after a relaunch) sees the same request.
    let reopened = ArgusService::open(tmp.path().join("home")).unwrap();
    let pending = reopened.list_pending_permissions();
    assert!(
        pending.iter().any(|(id, _)| id == &request_id),
        "pending approval must be persisted: {pending:?}"
    );
    reopened.resolve_permission(&request_id, true).unwrap();
    match reopened
        .agent_read_file("research", inside.to_str().unwrap())
        .unwrap()
    {
        crate::ToolOutcome::Allowed { content, .. } => assert!(content.contains("SQLite")),
        other => panic!("expected allowed after restart approval, got {other:?}"),
    }
}

#[test]
fn expired_approvals_cannot_be_resolved() {
    let (_tmp, service) = service();
    let now = argus_core::ids::now_ms();
    let id = service
        .db()
        .create_approval(
            &argus_core::permissions::PermissionRequest {
                agent_id: "research".into(),
                capability: argus_core::permissions::Capability::FilesystemRead,
                resource: "/tmp/anything".into(),
                reason: "expired test".into(),
            },
            now - 1_000,
            now - 500,
        )
        .unwrap();

    let err = service.resolve_permission(&id, true).unwrap_err();
    assert!(err.to_string().contains("expired"), "{err}");
    assert!(!service
        .list_pending_permissions()
        .iter()
        .any(|(pending, _)| pending == &id));
}
