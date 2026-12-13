//! `argus` — the developer CLI.
//!
//! Every command goes through the same `ArgusService` the desktop app uses, so
//! the CLI is a first-class surface, not a mock. Output is plain text; machine
//! output is available with `--json`.

use argus_core::config::ArgusConfig;
use argus_core::models::{ActivityKind, Confidence, MemoryKind, ProposalStatus, ProviderKind};
use argus_runtime::service::{NewMemoryInput, ProviderInput};
use argus_runtime::{ArgusService, ChatStart, NullSink};
use clap::{Parser, Subcommand};
use std::process::ExitCode;
use std::sync::Arc;

#[derive(Parser)]
#[command(
    name = "argus",
    version,
    about = "ArgusOS — your computer, your intelligence, your control.",
    long_about = "Local-first AI workspace: index approved folders, search them, chat with a local or \
explicitly configured model, and manage project memory. All data stays in the Argus home directory."
)]
struct Cli {
    /// Override the data directory (defaults to the platform application data dir).
    #[arg(long, global = true, env = "ARGUS_HOME")]
    home: Option<std::path::PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Print the ArgusOS CLI version.
    Version,
    /// Show version, data directory, index and provider status.
    Status {
        #[arg(long)]
        json: bool,
    },
    /// Run self-checks and print each result.
    Doctor,
    /// Manage approved folders.
    Folders {
        #[command(subcommand)]
        action: FolderAction,
    },
    /// Index one folder or all folders.
    Index {
        /// Folder id (see `argus folders list`). Omit to index all enabled folders.
        folder: Option<String>,
    },
    /// Search the index.
    Search {
        query: String,
        #[arg(long)]
        folder: Option<String>,
        #[arg(long, default_value_t = 10)]
        limit: u32,
    },
    /// Ask a model a question (local-first).
    Chat {
        message: String,
        #[arg(long)]
        provider: Option<String>,
        #[arg(long)]
        model: Option<String>,
        #[arg(long)]
        project: Option<String>,
    },
    /// Manage model providers.
    Models {
        #[command(subcommand)]
        action: ModelAction,
    },
    /// Manage project memory.
    Memory {
        #[command(subcommand)]
        action: MemoryAction,
    },
    /// List or run built-in agents.
    Agents {
        #[command(subcommand)]
        action: AgentAction,
    },
    /// Inspect the activity log.
    Activity {
        #[arg(long)]
        kind: Option<String>,
        #[arg(long, default_value_t = 20)]
        limit: u32,
        #[arg(long)]
        json: bool,
    },
    /// Review pending file-write proposals.
    Proposals {
        #[command(subcommand)]
        action: ProposalAction,
    },
    /// Review and resolve agent access requests.
    Permissions {
        #[command(subcommand)]
        action: PermissionAction,
    },
    /// Print or edit configuration.
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
}

#[derive(Subcommand)]
enum FolderAction {
    /// Approve a directory for indexing.
    Add {
        path: String,
        #[arg(long)]
        label: Option<String>,
    },
    /// List approved folders.
    List,
    /// Remove a folder and its index.
    Remove { id: String },
}

#[derive(Subcommand)]
enum ModelAction {
    /// List configured providers (never prints credentials).
    List,
    /// Add an OpenAI-compatible or local provider.
    Add {
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        label: String,
        #[arg(long)]
        base_url: String,
        #[arg(long)]
        model: Vec<String>,
        /// Read from the ARGUS_API_KEY environment variable; never passed on the
        /// command line so it does not land in shell history.
        #[arg(long)]
        local: bool,
    },
    /// Health-check one provider.
    Check { id: String },
    /// Remove a provider and its stored credential.
    Remove { id: String },
}

#[derive(Subcommand)]
enum MemoryAction {
    /// List memories (optionally for one project).
    List {
        #[arg(long)]
        project: Option<String>,
    },
    /// Create a memory.
    Add {
        title: String,
        body: String,
        #[arg(long, default_value = "note")]
        kind: String,
        #[arg(long)]
        project: Option<String>,
        #[arg(long, default_value_t = true)]
        confirmed: bool,
    },
    /// Search memories.
    Search { query: String },
    /// Export memories as JSON.
    Export {
        #[arg(long)]
        project: Option<String>,
    },
    /// Delete a memory.
    Delete { id: String },
}

#[derive(Subcommand)]
enum AgentAction {
    /// List built-in agents and their capabilities.
    List,
    /// Run an agent on a task.
    Run {
        agent: String,
        task: String,
        #[arg(long)]
        project: Option<String>,
    },
}

#[derive(Subcommand)]
enum ProposalAction {
    /// List proposals (pending by default).
    List {
        #[arg(long)]
        all: bool,
    },
    /// Apply a reviewed proposal.
    Apply { id: String },
    /// Reject a proposal.
    Reject { id: String },
}

#[derive(Subcommand)]
enum PermissionAction {
    /// List outstanding approval requests.
    List,
    /// Ask the broker for access on behalf of an agent.
    Request { agent: String, path: String },
    /// Approve one operation (the grant expires in ten minutes).
    Approve { id: String },
    /// Deny a request.
    Deny { id: String },
    /// Perform the single read an approval permits.
    Read { agent: String, path: String },
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Print the current configuration.
    Show,
    /// Set the routing policy: local-only, explicit-only, cloud-allowed.
    SetPolicy { policy: String },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    // Version is deliberately handled before the service is opened: it must work
    // with an unwritable or absent data directory (for packaging smoke tests).
    if matches!(&cli.command, Command::Version) {
        println!("argus {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let data_dir = match cli.home {
        Some(dir) => dir,
        None => argus_core::config::default_data_dir()?,
    };
    let service = ArgusService::open(&data_dir)?;
    match cli.command {
        Command::Version => unreachable!("handled before the service is opened"),
        Command::Status { json } => status(&service, json),
        Command::Doctor => {
            for check in service.doctor()? {
                println!(
                    "{}  {:<14} {}",
                    if check.ok { "ok  " } else { "FAIL" },
                    check.name,
                    check.detail
                );
            }
            println!("\ndata: {}", service.data_dir().display());
            Ok(())
        }
        Command::Folders { action } => folders(&service, action),
        Command::Index { folder } => index(&service, folder),
        Command::Search {
            query,
            folder,
            limit,
        } => {
            let hits = service.search(&query, folder, limit)?;
            if hits.is_empty() {
                println!("No matches. Add and index a folder first (`argus folders add <path>`).");
            }
            for hit in hits {
                println!(
                    "\n{}  ({}, {})",
                    hit.document.name,
                    hit.document.kind_label(),
                    argus_core::ids::Bytes(hit.document.size).as_human()
                );
                println!("  {}", hit.document.path);
                if !hit.excerpt.is_empty() {
                    println!("  {}", hit.excerpt);
                }
            }
            Ok(())
        }
        Command::Chat {
            message,
            provider,
            model,
            project,
        } => {
            let text = service.chat_blocking(ChatStart {
                conversation_id: None,
                project_id: project,
                provider_id: provider,
                model,
                message,
                include_context: true,
                folder_scope: None,
                system_prompt: None,
            })?;
            println!("{text}");
            Ok(())
        }
        Command::Models { action } => models(&service, action),
        Command::Memory { action } => memory(&service, action),
        Command::Agents { action } => agents(service, action),
        Command::Activity { kind, limit, json } => activity(&service, kind, limit, json),
        Command::Proposals { action } => proposals(&service, action),
        Command::Permissions { action } => permissions(&service, action),
        Command::Config { action } => config(&service, action),
    }
}

fn status(service: &Arc<ArgusService>, json: bool) -> Result<(), Box<dyn std::error::Error>> {
    let status = service.status()?;
    if json {
        println!("{}", serde_json::to_string_pretty(&status)?);
        return Ok(());
    }
    println!(
        "ArgusOS {}  ({} · schema v{})",
        status.version, status.platform, status.schema_version
    );
    println!("data        {}", status.data_dir);
    println!(
        "database    {}",
        argus_core::ids::Bytes(status.database_bytes).as_human()
    );
    println!("folders     {}", status.folders);
    println!(
        "documents   {} ({} with text, {} chunks, {} indexed)",
        status.documents,
        status.text_documents,
        status.chunks,
        argus_core::ids::Bytes(status.indexed_bytes as u64).as_human()
    );
    println!("providers   {}", status.providers);
    println!("routing     {:?}", status.routing_policy);
    println!("sandbox     {}", status.sandbox);
    if status.providers <= 1 {
        println!("\nOnly the offline mock provider is configured. Add a local model with\n  argus models add --local --label \"llama.cpp\" --base-url http://127.0.0.1:8080/v1 --model <model>");
    }
    Ok(())
}

fn folders(
    service: &Arc<ArgusService>,
    action: FolderAction,
) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        FolderAction::Add { path, label } => {
            let label = label.unwrap_or_else(|| {
                std::path::Path::new(&path)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "folder".into())
            });
            let folder = service.add_folder(&path, &label)?;
            println!("approved {} ({})", folder.path, folder.id);
        }
        FolderAction::List => {
            let folders = service.list_folders()?;
            if folders.is_empty() {
                println!("No folders approved yet.");
            }
            for folder in folders {
                println!(
                    "{}  {:>5} docs  {}",
                    folder.id, folder.document_count, folder.path
                );
            }
        }
        FolderAction::Remove { id } => {
            service.remove_folder(&id)?;
            println!("removed {id}");
        }
    }
    Ok(())
}

fn index(
    service: &Arc<ArgusService>,
    folder: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let targets = match folder {
        Some(id) => vec![id],
        None => service
            .list_folders()?
            .into_iter()
            .filter(|f| f.enabled)
            .map(|f| f.id)
            .collect(),
    };
    if targets.is_empty() {
        println!("Nothing to index. Add a folder first.");
        return Ok(());
    }
    for id in targets {
        let handle = service.index_folder(&id, Arc::new(NullSink))?;
        println!(
            "indexed {id} (cancel token {})",
            if handle.cancel.is_cancelled() {
                "used"
            } else {
                "unused"
            }
        );
    }
    Ok(())
}

fn models(
    service: &Arc<ArgusService>,
    action: ModelAction,
) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        ModelAction::List => {
            for provider in service.list_providers()? {
                println!(
                    "{}  {}  {}{}  models: {}",
                    provider.id,
                    provider.label,
                    if provider.is_local { "local" } else { "cloud" },
                    if provider.has_credential {
                        " · key stored"
                    } else {
                        ""
                    },
                    if provider.models.is_empty() {
                        "—".to_string()
                    } else {
                        provider.models.join(", ")
                    }
                );
            }
        }
        ModelAction::Add {
            id,
            label,
            base_url,
            model,
            local,
        } => {
            let api_key = std::env::var("ARGUS_API_KEY").ok();
            if !local && api_key.is_none() {
                eprintln!(
                    "note: no ARGUS_API_KEY set; adding a cloud provider without a credential"
                );
            }
            let provider = service.add_provider(ProviderInput {
                id,
                label,
                kind: if local {
                    ProviderKind::Local
                } else {
                    ProviderKind::OpenAiCompatible
                },
                base_url: Some(base_url),
                models: if model.is_empty() {
                    vec!["default".into()]
                } else {
                    model
                },
                api_key,
            })?;
            println!(
                "added {} ({}{})",
                provider.id,
                if provider.is_local { "local" } else { "cloud" },
                if provider.has_credential {
                    ", credential stored"
                } else {
                    ""
                }
            );
            if !provider.is_local {
                println!("cloud providers are blocked until you set the routing policy to explicit-only or cloud-allowed");
            }
        }
        ModelAction::Check { id } => {
            let check = service.check_provider(&id)?;
            println!(
                "{}  {}  {}",
                if check.ok { "ok" } else { "FAIL" },
                check.message,
                check
                    .latency_ms
                    .map(|l| format!("{l}ms"))
                    .unwrap_or_default()
            );
        }
        ModelAction::Remove { id } => {
            service.remove_provider(&id)?;
            println!("removed {id}");
        }
    }
    Ok(())
}

fn memory(
    service: &Arc<ArgusService>,
    action: MemoryAction,
) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        MemoryAction::List { project } => {
            for memory in service.list_memories(project.as_deref(), None)? {
                println!(
                    "{}  {:<12} {} — {}",
                    memory.id,
                    format!("{:?}", memory.kind).to_lowercase(),
                    memory.title,
                    memory.body.lines().next().unwrap_or("")
                );
            }
        }
        MemoryAction::Add {
            title,
            body,
            kind,
            project,
            confirmed,
        } => {
            let memory = service.create_memory(NewMemoryInput {
                project_id: project,
                kind: parse_memory_kind(&kind),
                title,
                body,
                confidence: Some(if confirmed {
                    Confidence::Confirmed
                } else {
                    Confidence::Inferred
                }),
                source_ref: None,
                note: Some("added via argus CLI".into()),
                origin: Some("user".into()),
            })?;
            println!("stored {} ({})", memory.id, memory.title);
        }
        MemoryAction::Search { query } => {
            for memory in service.search_memories(&query, 20)? {
                println!("{}  {}", memory.id, memory.title);
            }
        }
        MemoryAction::Export { project } => {
            println!(
                "{}",
                serde_json::to_string_pretty(&service.export_memories(project.as_deref())?)?
            );
        }
        MemoryAction::Delete { id } => {
            service.delete_memory(&id)?;
            println!("deleted {id}");
        }
    }
    Ok(())
}

fn agents(
    service: Arc<ArgusService>,
    action: AgentAction,
) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        AgentAction::List => {
            for agent in service.list_agents() {
                let capabilities = agent
                    .capabilities
                    .iter()
                    .map(|c| c.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                println!(
                    "{}\n  {}\n  capabilities: {}",
                    agent.id, agent.purpose, capabilities
                );
            }
        }
        AgentAction::Run {
            agent,
            task,
            project,
        } => {
            let run = service.run_agent(&agent, &task, project.as_deref(), Arc::new(NullSink))?;
            println!("{}", run.result.unwrap_or_else(|| "(no output)".into()));
        }
    }
    Ok(())
}

fn activity(
    service: &Arc<ArgusService>,
    kind: Option<String>,
    limit: u32,
    json: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let kind = kind.as_deref().and_then(parse_activity_kind);
    let records = service.list_activity(kind, limit, 0)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&records)?);
        return Ok(());
    }
    for record in records {
        println!(
            "{}  {:<10} {:<20} {}",
            record.ts.0,
            format!("{:?}", record.kind).to_lowercase(),
            record.actor,
            record.summary
        );
    }
    Ok(())
}

fn proposals(
    service: &Arc<ArgusService>,
    action: ProposalAction,
) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        ProposalAction::List { all } => {
            let status = if all {
                None
            } else {
                Some(ProposalStatus::Pending)
            };
            for proposal in service.list_proposals(status)? {
                println!("{}  {:?}  {}", proposal.id, proposal.status, proposal.path);
            }
        }
        ProposalAction::Apply { id } => {
            service.apply_proposal(&id)?;
            println!("applied {id}");
        }
        ProposalAction::Reject { id } => {
            service.reject_proposal(&id)?;
            println!("rejected {id}");
        }
    }
    Ok(())
}

fn permissions(
    service: &Arc<ArgusService>,
    action: PermissionAction,
) -> Result<(), Box<dyn std::error::Error>> {
    use argus_core::permissions::{Capability, Decision, PermissionRequest};
    match action {
        PermissionAction::List => {
            let pending = service.list_pending_permissions();
            if pending.is_empty() {
                println!("No pending approval requests.");
            }
            for (id, request) in pending {
                println!(
                    "{id}  {}  {}  {}",
                    request.agent_id, request.capability, request.resource
                );
            }
        }
        PermissionAction::Request { agent, path } => {
            let decision = service.request_permission(PermissionRequest {
                agent_id: agent,
                capability: Capability::FilesystemRead,
                resource: path,
                reason: "requested from argus CLI".into(),
            })?;
            match decision {
                Decision::Allow { rule } => println!("allowed ({rule})"),
                Decision::NeedsApproval { reason, request_id } => {
                    println!("approval required: {reason}");
                    println!("request: {request_id}");
                    println!("resolve with: argus permissions approve {request_id}");
                }
                Decision::Deny { reason } => println!("denied: {reason}"),
            }
        }
        PermissionAction::Approve { id } => {
            service.resolve_permission(&id, true)?;
            println!("approved {id} (one operation, ten minutes)");
        }
        PermissionAction::Deny { id } => {
            service.resolve_permission(&id, false)?;
            println!("denied {id}");
        }
        PermissionAction::Read { agent, path } => match service.agent_read_file(&agent, &path)? {
            argus_runtime::ToolOutcome::Allowed {
                content,
                truncated,
                bytes,
            } => {
                println!(
                    "allowed ({bytes} bytes{})",
                    if truncated { ", truncated" } else { "" }
                );
                println!("{content}");
            }
            argus_runtime::ToolOutcome::Denied { reason } => println!("denied: {reason}"),
        },
    }
    Ok(())
}

fn config(
    service: &Arc<ArgusService>,
    action: ConfigAction,
) -> Result<(), Box<dyn std::error::Error>> {
    match action {
        ConfigAction::Show => {
            println!("{}", serde_json::to_string_pretty(&service.config())?);
        }
        ConfigAction::SetPolicy { policy } => {
            let mut config = service.config();
            config.routing_policy = match policy.as_str() {
                "local-only" => argus_core::models::RoutingPolicy::LocalOnly,
                "explicit-only" => argus_core::models::RoutingPolicy::ExplicitOnly,
                "cloud-allowed" => argus_core::models::RoutingPolicy::CloudAllowed,
                other => {
                    return Err(format!(
                        "unknown policy `{other}` (local-only | explicit-only | cloud-allowed)"
                    )
                    .into())
                }
            };
            service.save_config(&config)?;
            println!("routing policy set to {:?}", config.routing_policy);
            let _ = ArgusConfig::config_path(service.data_dir());
        }
    }
    Ok(())
}

fn parse_memory_kind(value: &str) -> MemoryKind {
    match value {
        "preference" => MemoryKind::Preference,
        "project" => MemoryKind::Project,
        "decision" => MemoryKind::Decision,
        "architecture" => MemoryKind::Architecture,
        "file" => MemoryKind::File,
        "task" => MemoryKind::Task,
        "research" => MemoryKind::Research,
        _ => MemoryKind::Note,
    }
}

fn parse_activity_kind(value: &str) -> Option<ActivityKind> {
    Some(match value {
        "index" => ActivityKind::Index,
        "search" => ActivityKind::Search,
        "chat" => ActivityKind::Chat,
        "agent" => ActivityKind::Agent,
        "permission" => ActivityKind::Permission,
        "memory" => ActivityKind::Memory,
        "project" => ActivityKind::Project,
        "system" => ActivityKind::System,
        _ => return None,
    })
}

trait KindLabel {
    fn kind_label(&self) -> &'static str;
}

impl KindLabel for argus_core::models::Document {
    fn kind_label(&self) -> &'static str {
        match self.kind {
            argus_core::models::DocKind::Text => "text",
            argus_core::models::DocKind::Metadata => "metadata",
        }
    }
}
