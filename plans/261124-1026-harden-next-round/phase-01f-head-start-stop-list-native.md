# Phase 1f: Head start, stop and list native

Layer: T2–T3 session. Size: 1.5 agent session(s). Depends on: 1e. Wave 7.

Runs as 2 sessions on one branch: each session ends at a green checkpoint commit (a named step boundary), never mid-step.

Retires: routes `session` (start/stop/list/write/save); the Node files go in 1g.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t2t3-t8.md §4 E2 and (d)
- src/session-host/{head-start,head-stop,head-list,head-plan,head-grants,client,head-request-client}.mjs
- packages/session-host/contracts/head-permissions.v1.json
- apps/fgos/src/routing.rs (`OTHER_CLIENT_DOORS`)

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `apps/fgos/src/wiring/head_session/`
- `apps/fgos/src/wiring/mod.rs`
- `apps/fgos/src/routing.rs`
- `apps/fgos/tests/head_session.rs`
- `packages/session-host/rust/src/placement.rs`
- `packages/session-host/rust/src/lib.rs`
- `packages/supervision/rust/src/portfolio.rs`
- `src/cli/command-registry.mjs`
- `bin/fgos.mjs`
- `packages/component-authority/model/doors/execution-s-node-seam.yaml`
- `.claude/agents/secretary.md`
- `.claude/agents/supervisor.md`
- `core/agents/`
- `core/skills/fgos-secretary/`
- `core/skills/fgos-supervisor/`
- `packages/agent-start-context/goldens/`
- `packages/host-runtime/contracts/command-routes.json`
- `packages/host-runtime/contracts/command-manifest.json`
- `packages/session-host/rust/src/permissions.rs`
- `packages/session-host/rust/tests/permissions.rs`

## Steps

1. Add `cage_of(persona, plan_dir)` to `packages/session-host/rust/src/permissions.rs`: the lead's write cage is exactly `plans/<dir>`, refused without a plan dir (`plan-not-found`), hyphenated persona split (today only in `head-grants.mjs:60-62`; the table gives the lead `writes: []`). Tests for each.
2. Add `apps/fgos/src/wiring/head_session/{mod,start,stop,list}.rs`: start (grant resolved before launch, already/role-held refusal, `originHold` refusal for a plan held by another machine, `rotation-in-progress` refusal, planner claim ticket, lead worktree ensure, wake decision; `head-start.mjs:540-560`), stop (sleep facts, dead-supervisor end), list (join). The placement record writer goes to `packages/session-host/rust/src/placement.rs`; plan-of-head and head names reuse `supervision` `portfolio.rs`. Checkpoint commit after start.
3. Route `session write|save|start` frames through `head_client.rs`; remove them from `OTHER_CLIENT_DOORS`.
4. Make `session` native except `rotate` (1g) (`node scripts/export-command-selectors.mjs`); drop the bin arm. Delete no Node file: `head-request.mjs` still imports all seven until 1g (`:18-24`). Move their tests to `apps/fgos/tests/head_session.rs`, `packages/supervision/rust/tests/portfolio.rs`, `packages/session-host/rust/tests/permissions.rs`.
5. Retarget the agent texts that name `GRANTS` in `src/session-host/head-grants.mjs` to `packages/session-host/contracts/head-permissions.v1.json` (`.claude/agents/`, `core/agents/`, the secretary and supervisor skills); regenerate goldens.
6. Remove the three head entries from `execution-s-node-seam.yaml`. Done in 1g instead: the entries count real imports of `head-start.mjs` and `head-stop.mjs`, which step 4 keeps (the Node relay of a confined `session start|stop` still calls them), so they go with those files.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-session-host -p fgos-supervision`
- `cargo test -p fgos --test head_session --test questions_head --test session_write_publish --test sleeping_lead_worktree`
- run-one `test/architecture.test.mjs test/rust-host/command-routes.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. 1f and 1g land together (fg-server2, quiet window): lineage files stay byte-compatible.
