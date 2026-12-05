# Phase 5: A confined claude round is trusted in its repository

Capability: `code:implement`. Row: `p-ate7pcs23w`.

## Facts

`seed_workspace_trust` in `packages/execution/engine/src/transport_round/round.rs` seeds trust for the cwd and every
`--add-dir`, through `seed_claude_config_trust` (`packages/run-supervisor/rust/src/controller/trust_store.rs`), into
the round's private home. Yet the 2026-12-03 run
`.fgos/assignments/unit-run-1796285803540-025275a4/producer/1-fb2/runs/01/stderr.log` shows a private home under
`/tmp/fgos-confinement/.../home/.claude.json` with no trust entry for the repository root. No engine test covers
`seed_workspace_trust`. The tier-5 plan left the live half to the supervisor.

## Files

`transport_round/round.rs`, `controller/trust_store.rs`, `packages/execution/engine/tests/transport_round.rs`.

## Steps

1. Prove from the code and that run's files which path skipped the seed (for example the seed writing a home other
   than the one the confined round mounts, or not being called for that transport). Record the cause for the closing
   report.
2. Fix that cause in place; no second seeding path.
3. Test: a confined claude round's private home carries trust for the repository root and every `--add-dir`.

## Verify

`cargo test -p fgos-execution-engine --test transport_round` and `cargo test -p fgos-run-supervisor` pass. Live half
(debt-ok): one `fgos run --provider claude --writes` round in the integration worktree starts with no trust prompt.

## Rollback

Revert the phase commit.
