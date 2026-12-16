# Phase 1e: Head-socket relay verbs native

Layer: T2–T3 session (run-supervisor). Size: 1 agent session(s). Depends on: 1d. Wave 6.

Retires: route `request`; Node ~700 lines.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t2t3-t8.md §4 E1
- packages/run-supervisor/rust/src/head_request.rs
- src/session-host/head-request.mjs
- packages/run-supervisor/contracts/head-request.v1.json

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `packages/run-supervisor/rust/src/head_request.rs`
- `packages/run-supervisor/rust/src/route.rs`
- `packages/run-supervisor/rust/tests/`
- `packages/run-supervisor/contracts/head-request.v1.json`
- `src/session-host/head-request.mjs`
- `test/session-host/head-request.test.mjs`
- `src/cli/command-registry.mjs`
- `bin/fgos.mjs`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `packages/host-runtime/contracts/command-routes.json`
- `packages/host-runtime/contracts/command-manifest.json`
- `test/architecture.test.mjs`
- `packages/run-supervisor/contracts/head-request-refusals.v1.json`

## Steps

1. Before porting, record every refusal code of `head-request.mjs` as vectors (input argv, persona, expected code) in `packages/run-supervisor/contracts/head-request-refusals.v1.json`: `land` lead-only, own branch, footprint and grant (`:325-370`); `supervisor widen` own plan (`:373-400`); secretary `run` ceilings and linked worktree (`:438-500`); lead `run` footprint (`:506-528`); `worktree create` lead-only and absolute path outside the project root (`:866-884`); `metrics record` only `fgos.coordination.*` (`:921-932`); any argv token starting with `-` (`:139`).
2. Answer in `head_request.rs` the relay verbs (`land`, `run`, `worktree create`, `metrics record`, `supervisor done|widen`, `questions *`) and `request result`, each with its argument checks; every vector has a Rust test. The table check alone (`policy_refusal`, `:1972-1988`) is not enough.
3. The detached ticket runner becomes `fgos internal head-ticket --ticket <file>`: it runs `current_exe`, never the file's `hostBin`; refuses a ticket whose canonical path is not under `.fgos/runtime/head-tickets/<role>/`; re-checks the argv against the persona table. A negative test for each.
4. Keep the ticket shape and `.progress` sidecar byte-compatible (`head-request.v1.json`); a ticket written by Node before the switch is read by Rust.
5. Make `request` native (`node scripts/export-command-selectors.mjs`); delete the relay arms of `head-request.mjs` and its `bin/fgos.mjs` case; keep `startTicket`/`claimsItem` and `stopVerb` (`:299-323`, `:893-917`), which 1g ports; move the relay cases of `test/session-host/head-request.test.mjs` to `packages/run-supervisor/rust/tests/`.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-run-supervisor head_request`
- `cargo test -p fgos --test questions_head`
- every code in `head-request-refusals.v1.json` has a Rust test (a test walks the file)
- run-one `test/session-host/head-request.test.mjs` (remaining cases)

## Outcome (2026-12-14)

- The run supervisor sends each policy verb to its own host route (`policy_route` in `head_request.rs`):
  `internal head-relay` for `land`, `supervisor widen`, `run`, `request result`, `worktree create`, `metrics record`,
  `supervisor done`; `internal head-questions` for `questions *` (the host route that already served them, now reached
  without the Node payload); `internal head-request` (Node) only for the session lineage verbs `session start|stop|
  rotate|list`, which 1f and 1g port.
- `packages/run-supervisor/rust/src/head_relay.rs` holds the argument rules of the relay verbs behind ports the host
  fills; `head_ticket.rs` holds the ticket file (write, admit, settle, read; byte-compatible with `head-request.v1.json`
  and the `.progress` sidecar). `apps/fgos/src/wiring/head_relay.rs` fills the ports and serves `internal head-relay`,
  `internal head-ticket --ticket <file>` (runs `current_exe`, never the ticket's `hostBin`; refuses a ticket outside
  `.fgos/runtime/head-tickets/<head>/`, a settled one, or an argv the persona may not ask for) and `--stop-self`, and
  the native verb `fgos request result` (`run-supervisor.request-result`).
- Refusals recorded first as 97 vectors over 18 codes in `contracts/head-request-refusals.v1.json`; owning proof
  `packages/run-supervisor/rust/tests/head_relay.rs` walks every vector and checks every code is produced. Route
  wiring proof: `apps/fgos/tests/head_relay.rs` (sealed-envelope caller, own tickets, ticket runner negatives, and the
  `fgos request result` CLI arm).
- Node: `head-request.mjs` 1175 -> 429 lines (keeps `startHead`/`rotateHead`/`listHeadSessions`, the start ticket,
  `stopVerb` and rotation, whose session start ticket is now run by `fgos internal head-ticket`);
  `head-request.test.mjs` keeps its session cases; the `request` case of `bin/fgos.mjs` and the relay verb constants of
  `head-request-client.mjs` are gone.
- Verify: `cargo test -p fgos-run-supervisor head_request` (needs the `internal_harness` example built; a filtered run
  in a freshly cleaned shared target does not build it), `--test head_relay`, `cargo test -p fgos --test head_relay
  --test questions_head`, run-one of `head-request`, `session-verb`, `command-routes`, `architecture`, `contracts`,
  `head-start|stop|list|rotation`, `rotate`, `fgos-shell-integration`: all green.

Retired tests and their owners:
- Relay cases of `test/session-host/head-request.test.mjs` -> the vectors walk in
  `packages/run-supervisor/rust/tests/head_relay.rs` and the unit tests of `head_relay.rs` / `head_ticket.rs`.
- `questions_head.rs` `the_payload_entry_runs_a_head_ask_through_the_real_host_route...`: behaviour removed (the
  Node payload no longer answers `questions ask`); the routing is owned by `a_forwarded_raise_uses_the_project_store...`
  in `packages/run-supervisor/rust/tests/head_request.rs` (the ask frame goes to `head-questions`), the asker rule by
  the socket tests of `questions_head.rs`.
- `test/cli/session-verb.test.mjs` two `request result` cases -> `apps/fgos/tests/head_relay.rs`
  `request_result_reads_the_tickets_of_the_head_role_and_takes_its_wait_as_a_separate_token` (same assertions), in the
  test file of the module that now owns the verb.

Deviations:
- The relay rules live in two new run-supervisor modules plus a host wiring file, not in `head_request.rs`:
  run-supervisor cannot depend on supervision or config, so the host fills ports. Files outside the footprint:
  `apps/fgos/src/{main.rs,cli_projector.rs,routing.rs,wiring/mod.rs,wiring/head_relay.rs}`, `apps/fgos/tests/
  {head_relay.rs,questions_head.rs}`, `packages/host-runtime/rust/src/catalog.rs`,
  `packages/host-runtime/contracts/command-route-annotations.json`, `packages/run-supervisor/rust/{Cargo.toml,
  src/lib.rs,src/head_relay.rs,src/head_ticket.rs}`, `packages/run-supervisor/contracts/
  internal-route.run-supervisor.v1.json`, `src/session-host/head-request-client.mjs`, `test/cli/session-verb.test.mjs`,
  `packages/component-authority/model/contracts.yaml` (rows for the new vectors file and for 1b's
  `git/delete-guard-vectors.v1`, whose missing row was a branch red in `model_checks`),
  `packages/component-authority/model/doors/execution-s-node-seam.yaml` (stale `head-request.mjs` debt row),
  `docs/platform/architecture-map.md` (rendered), `packages/git/contracts/mutation-census.v1.json` (regenerated),
  `changelog.d/261214-2230-harden-1e.md`.
- `test/node-files-baseline.txt` and `test/suite-baseline.json` unchanged: no Node file was deleted.
- Follow-up (outside the phase): the addon ops `writeScope.matches`, `matchesIncludingStore` and
  `readStoredUnitSummary` have no Node caller left; they stay until the addon contract version is bumped.
- Live proof (a head's `land`/`run` through the activated release) is fg-server2's.

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. Tickets stay byte-compatible both ways.
