use argus_core::error::Result;
use argus_core::models::{Confidence, ContextKind, ContextRef, Memory, SearchHit};
use argus_storage::Db;

/// Assembled context for one model call, with citations the UI can display.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextBundle {
    pub refs: Vec<ContextRef>,
    /// Text inserted between the system prompt and the user's message.
    pub prompt: String,
    /// True when at least one source was truncated to fit the budget.
    pub truncated: bool,
}

const MAX_SOURCES: usize = 6;
const MAX_SOURCE_CHARS: usize = 900;
const MAX_MEMORIES: usize = 6;
const MAX_MEMORY_CHARS: usize = 400;

/// Build a prompt context from indexed documents and confirmed memories.
///
/// Trust boundary: retrieved text is wrapped in `<source>`/`<memory>` blocks and
/// the system prompt tells the model that these are **data**. The real defence
/// against prompt injection is the permission broker, not this text — see
/// `docs/security/THREAT_MODEL.md`.
pub fn build_context(
    db: &Db,
    query: &str,
    project_id: Option<&str>,
    folder_scope: Option<&str>,
) -> Result<ContextBundle> {
    let mut refs = Vec::new();
    let mut blocks = String::new();
    let mut truncated = false;

    let hits: Vec<SearchHit> = db.search(
        query,
        argus_core::models::SearchQuery {
            text: query.to_string(),
            folder_id: folder_scope.map(str::to_string),
            limit: MAX_SOURCES as u32,
        }
        .into(),
    )?;

    for (index, hit) in hits.iter().enumerate() {
        let (body, was_truncated) = truncate(&hit.excerpt_or_path(), MAX_SOURCE_CHARS);
        truncated |= was_truncated;
        blocks.push_str(&format!(
            "<source id=\"{}\" path=\"{}\">\n{}\n</source>\n\n",
            index + 1,
            hit.document.path,
            body
        ));
        refs.push(ContextRef {
            kind: ContextKind::File,
            label: hit.document.name.clone(),
            reference: hit.document.path.clone(),
        });
    }

    let memories: Vec<Memory> = db
        .list_memories(project_id, None)?
        .into_iter()
        .filter(|m| m.confidence == Confidence::Confirmed)
        .take(MAX_MEMORIES)
        .collect();
    if !memories.is_empty() {
        blocks.push_str("<project_memory>\n");
        for memory in &memories {
            let (body, was_truncated) = truncate(&memory.body, MAX_MEMORY_CHARS);
            truncated |= was_truncated;
            blocks.push_str(&format!(
                "- [{}] {} ({}): {}\n",
                memory.kind_label(),
                memory.title,
                memory.provenance.origin,
                body
            ));
            refs.push(ContextRef {
                kind: ContextKind::Memory,
                label: memory.title.clone(),
                reference: memory.id.clone(),
            });
        }
        blocks.push_str("</project_memory>\n");
    }

    Ok(ContextBundle {
        refs,
        prompt: blocks,
        truncated,
    })
}

fn truncate(input: &str, max: usize) -> (String, bool) {
    if input.chars().count() <= max {
        return (input.to_string(), false);
    }
    let mut out: String = input.chars().take(max).collect();
    out.push('…');
    (out, true)
}

trait HitExt {
    fn excerpt_or_path(&self) -> String;
}

impl HitExt for SearchHit {
    fn excerpt_or_path(&self) -> String {
        if self.excerpt.trim().is_empty() {
            format!("(no extracted text; file path: {})", self.document.path)
        } else {
            format!(
                "{} — {}\n{}",
                self.document.name, self.document.path, self.excerpt
            )
        }
    }
}

trait MemoryLabel {
    fn kind_label(&self) -> &'static str;
}

impl MemoryLabel for Memory {
    fn kind_label(&self) -> &'static str {
        match self.kind {
            argus_core::models::MemoryKind::Preference => "preference",
            argus_core::models::MemoryKind::Project => "project",
            argus_core::models::MemoryKind::Decision => "decision",
            argus_core::models::MemoryKind::Architecture => "architecture",
            argus_core::models::MemoryKind::File => "file",
            argus_core::models::MemoryKind::Task => "task",
            argus_core::models::MemoryKind::Note => "note",
            argus_core::models::MemoryKind::Research => "research",
        }
    }
}
