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

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. Tickets stay byte-compatible both ways.
