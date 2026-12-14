# Phase 5b: Gateway and herdr dashboard off the Work verbs

Parked: the gate door plan rewrites the same gateway endpoints (its phases 5, 11); lifts: 261030-1029-harden-gate-door-two-levels

Layer: T7 Work (Rust callers). Size: 1 agent session(s). Depends on: 0. Wave 3.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t7-work-state.md §4 T7A-2
- reports/phase-00-inventory-t7-runner.md §1 Rust callers
- apps/fgos-gateway/src/{mcp,gateway}.rs
- packages/herdr-fgos-common/rust/src/fgos.rs:417-443

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `apps/fgos-gateway/`
- `packages/herdr-fgos-common/rust/src/fgos.rs`
- `herdr-dashboard/`
- `changelog.d/261214-2000-harden-5b.md`

## Steps

1. Rebind the read endpoints whose job a native verb does (`list`/`show`/`ready`/`graph`/`triage`/`rollup` → `backlog show|query`) and delete the runner endpoints (`take`/`return`/`reject`, `runner/tick`) (D-R12).
2. Delete the MCP `ask_work`/`answer_work` bindings outright, never rebinding them to `questions` (an owner answer is consent; the gateway exposes `questions answer` only over REST with `--source`, `gateway.rs:1007-1010`); a test asserts the MCP tool list holds no question answer. The REST `answer` stays on the Work path until 5h, then moves to `questions` (REST only). `approve_work` goes in 5f.
3. Rebind the herdr merge list and dashboard calls the same way; update their tests; one `changelog.d/261214-2000-harden-<phase>.md` fragment naming each rebound or deleted endpoint and its new response shape.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test --manifest-path apps/fgos-gateway/Cargo.toml`
- `cargo test --manifest-path herdr-dashboard/Cargo.toml`
- `cargo test -p herdr-fgos-common`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
