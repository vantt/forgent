# Phase 4: clean gate environment and a gate seat that names its holder

Rows: p-uasaspfcmd, p-oltzcvhioi.

## Inputs

- `packages/git/rust/src/worktree.rs:995-1014` (`worktree create` marks every tracked `.fgos` path skip-worktree
  and strips it) and `:1087` `materialize_committed_state` (the land candidate and the release check checkout
  already call it: `packages/git/rust/src/land.rs:870`, `packages/run-supervisor/rust/src/head_request.rs:3495-3540`).
- `packages/run-supervisor/rust/src/head_request.rs:4480-4515` (the head-request child clears its environment, then
  copies the supervisor's configured environment and removes only `FGOS_HEAD_REQUEST_SOCKET`, `FGOS_CONFINED`,
  `CLAUDE_PROJECT_DIR` and the claim variable) and `:2560-2585` (gate seat wait, `gate-lane-busy`).
- `apps/fgos/tests/cli_tests.rs:4773` (`dispatch_explain_lays_out_the_binding_of_a_capability_and_starts_no_node`,
  the case broken by an inherited `CLAUDE_CONFIG_DIR`); read only.
- `docs/platform/run-supervisor/spec.md`.
- Events 0753f9a9125d6d80, ed95a311ddce83b7 (seat contention 2026-12-07).

## Footprint

`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`packages/run-supervisor/rust/tests/gate_*.rs`, `packages/git/rust/src/worktree.rs`,
`packages/git/rust/tests/worktree.rs`, `docs/platform/run-supervisor/spec.md`.

## Steps

1. Find every path where a gate command (release checks, land gates, `release check --worktree`) runs in a
   checkout that `worktree create` stripped without `materialize_committed_state`. Reproduce the two red cargo
   tests and the door checks the supervisor saw by running them in a fresh `fgos worktree create` checkout. Route
   each such path through the existing `materialize_committed_state` (one door), never a second copy routine.
2. Scrub the gate child's environment: remove the agent-session variables a calling session carries
   (`CLAUDE_CONFIG_DIR` and the other agent CLI config and session variables that the worker env allowlist
   `packages/run-supervisor/contracts/worker-env-allowlist.v1.json` already keeps out). Reuse that allowlist or its
   reader if it fits; do not write a second list. One test: a gate started with `CLAUDE_CONFIG_DIR` set sees it
   unset.
3. Gate seat: a caller that waits on or is refused `gate-lane-busy` gets the holder's role, ticket id and since
   when, read from the seat's own record. One test in the `head_request.rs` tests. A release run queued behind a
   lead check keeps the seat's existing order; if the seat has no order today, record that in the report and the
   spec rather than adding a queue (RUL104: a queue is a new mechanism, listed for the owner in the closing report).
4. Update `docs/platform/run-supervisor/spec.md` for the scrubbed environment and the holder in the refusal.

## Verify

`cargo test -p fgos-run-supervisor` and `cargo test -p fgos-git --test worktree` exit 0;
`CLAUDE_CONFIG_DIR=/nonexistent cargo test -p fgos --test cli_tests dispatch_explain` passes when run through the
gate path (record the ticket in `reports/phase-04-gate-env.md`).

## Rollback

Revert the phase's commits.
