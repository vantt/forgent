# Phase 7: One session-identity order; graph spec line

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-yaq4izm2x5`; scan-tier-0 defect D1.

## Inputs

- `plan.md` Outcome 7, criteria 9 and 11.
- The row under `plans/backlog/`.
- `packages/identity/rust/src/resolve.rs` `ENV_ORDER` (7), the one order.
- `packages/git/node-addon/src/session_identity.rs` (namespace `sessionIdentity`: `resolve`, `sharedDirectory`,
  `mintAttempt`, `launcherEnv`).
- `src/util/session-identity.mjs` (`ENV_ORDER` 12, cache key 26) and `test/util/session-identity.test.mjs`.
- `plugins/fgOS/skills/terminal/terminal-port.sh` (it reads `FGOS_SESSION_ID` at about 15 before asking
  `fgos identity`).
- `packages/component-authority/model/doors/writer-and-session-id-environment.yaml`.
- `docs/platform/graph/spec.md` line 8; `packages/graph/rust/src/analysis.rs`, `packages/git/node-addon/src/graph.rs`,
  `src/state/graph-adapter.mjs`.

## Files it may write

`src/util/session-identity.mjs`, `test/util/session-identity.test.mjs`,
`packages/git/node-addon/src/session_identity.rs`, `plugins/fgOS/skills/terminal/terminal-port.sh`,
`packages/component-authority/model/doors/writer-and-session-id-environment.yaml`, `docs/platform/graph/spec.md`, and
its report.

## Steps

1. Export the order, or the resolved cache key, from the addon (`sessionIdentity.envOrder` or similar). Make
   `session-identity.mjs` build its cache key from it and delete its `ENV_ORDER`.
2. Make `terminal-port.sh` ask `fgos identity` first and read no session variable itself.
3. Make the door row cover the script (pattern or allowed list) so a new variable walk is caught.
4. Rewrite the graph spec's "Implementation" line to what main has, citing the three files.

## Verify

`node --test test/util/session-identity.test.mjs` and `node --test test/architecture.test.mjs` pass; `cargo test --locked -p fgos-node-addon` passes and the addon builds (`cargo build --locked -p fgos-node-addon`; `scripts/run-tests.mjs` builds it
for `npm test`); `rg -n ENV_ORDER src/util`
finds nothing. Pass condition: criteria 9 and 11.

## Rollback

Revert the phase's merge commit.
