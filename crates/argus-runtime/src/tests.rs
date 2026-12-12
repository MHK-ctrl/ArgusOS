use crate::{ArgusService, ChatStart, NullSink};
use argus_core::models::{ActivityKind, Confidence, MemoryKind, ProposalStatus};
use argus_core::permissions::{Capability, PermissionRequest};
use std::fs;
use std::sync::Arc;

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
            api_key: Some("sk-test-not-a-real-key".into()),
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

    // The API key never appears in the error or in the activity log.
    let activity = service.export_activity(50).unwrap();
    assert!(!activity.contains("sk-test-not-a-real-key"));
}
