# Phase 4: Gate fixture ignores the caller's agent directory

Capability: `code:implement`. Row: `p-uasaspfcmd` (the environment half, and the record of the stripped-worktree half).
Acceptance criterion 4.

## Inputs

- `apps/fgos/tests/cli_tests.rs` line 4536 (`struct ExecutionWorld`) and its `run` helper (the child's environment is
  built there); the test `dispatch_explain_lays_out_the_binding_of_a_capability_and_starts_no_node` (line 4773).
- `apps/fgos/src/wiring/unit_run_host/execution.rs:657` reads `CLAUDE_CONFIG_DIR`: the production reader is right to
  read it; the fixture must give the child its own world.
- Evidence the stripped-worktree half is already fixed for the two gate doors:
  `packages/git/rust/src/land.rs:872` and `packages/run-supervisor/rust/src/head_request.rs:3527` call
  `materialize_committed_state`; proof `packages/git/rust/tests/worktree.rs:920`.

## Footprint

`apps/fgos/tests/cli_tests.rs`.

## Steps

1. Reproduce read-only: run the one test with `CLAUDE_CONFIG_DIR=/tmp/x` in the environment; record the failure text in the
   land message.
2. Fix the fixture, not the production code: `ExecutionWorld::run` (and the other helpers that spawn the host in this
   file) removes the caller's agent session variables from the child (`CLAUDE_CONFIG_DIR`, `CLAUDE_PROJECT_DIR`,
   `FGOS_HEAD_REQUEST_SOCKET`, `FGOS_CONFINED`, `FGOS_ACTIVE_*` where the helper does not set them), so the world is
   what the test builds. No env switch that skips a check.
3. Do not touch `worktree create`'s stripping: it is by design (workers never see state). The lead skill already says
   to gate a worktree with `fgos release check --worktree`, which writes the committed `.fgos` into its check
   checkout; this phase adds no skill text. A direct `cargo test` inside a stripped worktree stays unsupported and the
   closing report says so.

## Verify

Owning proof: the same test, `CLAUDE_CONFIG_DIR=/tmp/x cargo test -p fgos --test cli_tests
dispatch_explain_lays_out_the_binding_of_a_capability_and_starts_no_node`, passes with the variable set and unset.
Then `cargo test -p fgos --test cli_tests dispatch` (one wiring family).

## Rollback

Revert the commit.
