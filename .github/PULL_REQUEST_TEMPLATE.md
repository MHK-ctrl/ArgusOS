## Summary

<!-- One or two sentences. What changes, and why? -->

## Type

- [ ] Bug fix
- [ ] Feature
- [ ] Performance
- [ ] Security
- [ ] Documentation
- [ ] Refactor (no behaviour change)

## Checklist

- [ ] `./scripts/check.sh` passes (fmt, clippy, tests, typecheck, frontend build)
- [ ] New behaviour has tests (Rust unit/integration, or frontend unit)
- [ ] No new capability or filesystem path is reachable without `PathPolicy` + broker
- [ ] No credential is logged, stored in SQLite/config, or included in error messages
- [ ] No silent provider fallback was introduced
- [ ] Docs updated (`README`, `ARCHITECTURE`, `SECURITY`, user guide) if behaviour changed
- [ ] UI changes use `--fb-*` tokens, keyboard accessible, dark and light checked
- [ ] No model, dataset or build artefact is committed
- [ ] `ROADMAP.md` / `CHANGELOG.md` updated if this changes the public status

## Test evidence

<!-- Paste the commands you ran and their result summary. Do not claim tests you did not run. -->

```
cargo test -p argus-…
npm run typecheck && npm test
```

## Screenshots (UI only)

<!-- Before/after, dark and light. -->
