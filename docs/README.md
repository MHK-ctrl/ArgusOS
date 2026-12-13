# Documentation index

| Document | Audience | What it covers |
|---|---|---|
| [`../README.md`](../README.md) | everyone | what ArgusOS is, honest status, quick start |
| [`../ARCHITECTURE.md`](../ARCHITECTURE.md) | engineers | layers, data flows, schema, trust boundaries |
| [`../SECURITY.md`](../SECURITY.md) | users, reviewers | enforced vs unenforced controls, reporting |
| [`security/THREAT_MODEL.md`](security/THREAT_MODEL.md) | security review | attack catalogue, tests, residual risk |
| [`../PERFORMANCE.md`](../PERFORMANCE.md) | engineers | budgets and measured numbers |
| [`../DECISIONS.md`](../DECISIONS.md) | contributors | 21 ADRs with trade-offs |
| [`../UI_DESIGN_SYSTEM.md`](../UI_DESIGN_SYSTEM.md) | designers, frontend | tokens, components, a11y, motion, responsive |
| [`../UI_ASSET_MAP.md`](../UI_ASSET_MAP.md) | reviewers | exact Freebuff provenance and exclusions |
| [`architecture/ipc.md`](architecture/ipc.md) | frontend/backend | every command and event |
| [`development/getting-started.md`](development/getting-started.md) | contributors | setup, run, test, troubleshoot |
| [`development/ci.md`](development/ci.md) | maintainers | what CI runs and why |
| [`user-guide/neural-search.md`](user-guide/neural-search.md) | users | indexing and search |
| [`user-guide/memory.md`](user-guide/memory.md) | users | memory and projects |
| [`user-guide/models.md`](user-guide/models.md) | users | providers, routing, credentials |
| [`user-guide/agents-and-safety.md`](user-guide/agents-and-safety.md) | users | agents, permissions, audit log |
| [`user-guide/offline.md`](user-guide/offline.md) | users | what works without a network |
| [`../ROADMAP.md`](../ROADMAP.md), [`../CHANGELOG.md`](../CHANGELOG.md) | everyone | status and history |
| [`reports/ARGUSOS_V02_SECURITY_AUDIT.md`](reports/ARGUSOS_V02_SECURITY_AUDIT.md) | security | 11 findings, fixes, residuals |
| [`reports/ARGUSOS_V02_IMPLEMENTATION_REPORT.md`](reports/ARGUSOS_V02_IMPLEMENTATION_REPORT.md) | reviewers | every changed file and why |
| [`reports/ARGUSOS_V02_TEST_EVIDENCE.md`](reports/ARGUSOS_V02_TEST_EVIDENCE.md) | reviewers | commands, counts, CLI transcript |
| [`reports/ARGUSOS_V02_RESOURCE_REGRESSION.md`](reports/ARGUSOS_V02_RESOURCE_REGRESSION.md) | performance | v0.1 → v0.2 measured deltas |
| [`reports/ARGUSOS_V02_KNOWN_LIMITATIONS.md`](reports/ARGUSOS_V02_KNOWN_LIMITATIONS.md) | everyone | residual risk |
| [`reports/ARGUSOS_V03_NPM_PACKAGING.md`](reports/ARGUSOS_V03_NPM_PACKAGING.md) | reviewers | npm package design and verification |
| [`reports/ARGUSOS_V03_DOCKER_IMPLEMENTATION.md`](reports/ARGUSOS_V03_DOCKER_IMPLEMENTATION.md) | packagers | Dockerfile, runtime, persistence |
| [`reports/ARGUSOS_V03_CONTAINER_SECURITY_REVIEW.md`](reports/ARGUSOS_V03_CONTAINER_SECURITY_REVIEW.md) | security | container threat review |
| [`reports/ARGUSOS_V03_TEST_EVIDENCE.md`](reports/ARGUSOS_V03_TEST_EVIDENCE.md) | reviewers | commands and exact results |
| [`reports/ARGUSOS_V04_DOCKERFILE_AUDIT.md`](reports/ARGUSOS_V04_DOCKERFILE_AUDIT.md) | engineers | Dockerfile, base contents, runtime assumptions |
| [`reports/ARGUSOS_V04_DOCKER_TEST_PLAN.md`](reports/ARGUSOS_V04_DOCKER_TEST_PLAN.md) | reviewers | 21-check container contract |
| [`reports/ARGUSOS_V04_SUPPLY_CHAIN_READINESS.md`](reports/ARGUSOS_V04_SUPPLY_CHAIN_READINESS.md) | security | SBOM/scan/sign/provenance status |
| [`reports/ARGUSOS_FINAL_HARDENING_AND_DISTRIBUTION_CLOSURE_REPORT.md`](reports/ARGUSOS_FINAL_HARDENING_AND_DISTRIBUTION_CLOSURE_REPORT.md) | everyone | final hardening, trusted publishing, provenance and all-green verification |
| [`reports/ARGUSOS_FINAL_DISTRIBUTION_COMPLETION_REPORT.md`](reports/ARGUSOS_FINAL_DISTRIBUTION_COMPLETION_REPORT.md) | everyone | npm, Docker Hub, image signing and end-to-end verification |
| [`reports/ARGUSOS_V09_FINAL_RELEASE_EXECUTION_REPORT.md`](reports/ARGUSOS_V09_FINAL_RELEASE_EXECUTION_REPORT.md) | everyone | v0.9 release/signing history; superseded distribution status |
| [`reports/ARGUSOS_V08_SUPPLY_CHAIN_AND_DISTRIBUTION_READINESS.md`](reports/ARGUSOS_V08_SUPPLY_CHAIN_AND_DISTRIBUTION_READINESS.md) | everyone | SBOMs, image scans, provenance, signing/npm/Docker readiness |
| [`../artifacts/README.md`](../artifacts/README.md) | reviewers | SBOMs, scan reports, signatures and provenance verification |
| [`reports/ARGUSOS_FINAL_RELEASE_CANDIDATE_REPORT.md`](reports/ARGUSOS_FINAL_RELEASE_CANDIDATE_REPORT.md) | everyone | v0.7 verified public source, CI, Docker and npm evidence |
| [`deployment/DOCKER_BUILD_AND_PUBLICATION_RUNBOOK.md`](deployment/DOCKER_BUILD_AND_PUBLICATION_RUNBOOK.md) | operators | build, test, persist, handoff, publish |
| [`releases/v0.2.0.md`](releases/v0.2.0.md) | everyone | published release notes and limitations |
| [`releases/v0.2.0-verification.md`](releases/v0.2.0-verification.md) | users | checksum, signature, provenance and load instructions |
| [`releases/v0.2.0-assets.md`](releases/v0.2.0-assets.md) | release owners | published asset manifest and checksums |
| [`../packages/npm/argusos/README.md`](../packages/npm/argusos/README.md) | npm users | install, use, limitations |
| [`../packaging/docker/README.md`](../packaging/docker/README.md) | container users | image, volume, network, publishing |
| [`../packaging/linux/README.md`](../packaging/linux/README.md) | packagers | Linux plan (not built) |

Historical baseline, readiness and CI-operation reports remain local and are excluded from the public tree because
they contain environment-specific operational details. The public reports above are technical, security and test
evidence.
