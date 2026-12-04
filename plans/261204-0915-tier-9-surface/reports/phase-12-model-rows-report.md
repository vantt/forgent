# Phase 12 report: model rows

## Changes
- `components.yaml` `packaging-distribution`: paths gain `install.sh`, `scripts/install.ps1`, `scripts/fgos-shell-integration.sh`, `docs/platform/packaging-distribution/`.
- `contracts.yaml`: the eight packaging-distribution prose-contract notes lose "(component path prefix did not cover this file)". Notes for `packages/*/contracts/` and the gateway reason are untouched (their paths are still not covered by a path prefix, or are outside this phase).
- `fgos-gateway`: spec already points at `docs/platform/herdr-web-dashboard/spec.md` (the spec that describes it; phase 11 rewrites its header). No edit needed.
- `work-state`: owns `scripts/check-decision-citation-drift.mjs` (helpers live in `src/state/retrospective-doors.mjs`), with an infra exception matching the `plan-contract-check.mjs` precedent.
- `learning-docs-registry`: the `knowledge-resolver.mjs` exception kept, reason rewritten to the settled one.
- `docs/platform/README.md`: `claude-plugin`, `decision-citation-drift`, `ui-spec` rows marked retired with the absorbing row. The claude-plugin row points at host-surface: its owns list covers CLI/API/plugin entrypoints, and component-boundary.md places the claude-plugin spec under the Host And Surface Layer.
- No generator: `docs/platform/README.md` is hand-written (no generator references it), so it was edited by hand.

## Verification
- `cargo test -p fgos-component-authority`: 57 + 28 passed, 0 failed.
- `node --test test/scripts/doc-health.test.mjs`: 12 pass. The combined run showed 1 failure, `test/architecture.test.mjs`.
- `test/architecture.test.mjs` is NOT verified. It fails at load (line 73, `loadModel`): `Rust host binary unavailable (FGOS_HOST_BIN unset and no active installation manifest)`. This is an environment gap, not an assertion failure. A `target/debug/fgos` exists, but the sandbox refused to run the test with `FGOS_HOST_BIN` set. The lead should run `FGOS_HOST_BIN=<host> node --test test/architecture.test.mjs`.
- `test/architecture.test.mjs` needed no edit: its only path mention (line 1549) names no moved path.
