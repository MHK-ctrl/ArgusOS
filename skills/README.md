# Skills

**v0.2 ships no downloadable skills.** The seven built-in agents are declared in
`crates/argus-runtime/src/agents.rs` as `AgentSpec` values — data, not code — so their purpose, system prompt and
capability list can be reviewed in one place and displayed verbatim in the Agent Hub.

## Why no marketplace yet

A public skill registry needs, at minimum:

1. A manifest schema (name, version, author, required capabilities, input/output JSON Schema, tool dependencies).
2. Integrity metadata (hash/signature) and a trust policy.
3. An isolated execution model. ArgusOS refuses `process.execute` today, so a “skill” could only be a prompt template
   plus broker-mediated tools — which the built-ins already are.

Shipping a marketplace before (1)–(3) exist would be security theatre.

## Planned manifest shape (not implemented)

```json
{
  "id": "document-summarizer",
  "version": "0.1.0",
  "author": "argusos-community",
  "description": "Condense a document into decisions, facts and open questions.",
  "capabilities": ["filesystem.read"],
  "scope": "project",
  "input_schema": { "type": "object", "properties": { "document_id": { "type": "string" } } },
  "output_schema": { "type": "object" },
  "integrity": { "sha256": "…" },
  "prompt": "You summarise documents…"
}
```

Any future loader must reject unknown capabilities, verify integrity, and route every tool call through
`PermissionBroker`. See `ROADMAP.md` (Phase 5/6) and `docs/security/THREAT_MODEL.md`.
