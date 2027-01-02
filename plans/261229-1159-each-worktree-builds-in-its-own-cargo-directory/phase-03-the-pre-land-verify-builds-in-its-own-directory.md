# Phase 3: The pre-land verify builds in its own directory

Capability: `code:implement`. Implements Approach 5 and criterion 4.

## Inputs

- `plan.md` (Facts, Approach 1 and 5); the name function of phase 1.
- `packages/run-supervisor/rust/src/head_request.rs`: `recipe_command` (it sets `CARGO_TARGET_DIR` and returns the open
  handle of that directory), its callers `run_answering_step` (the ticketed verify) and `run_with_env` (release steps).
- `packages/run-supervisor/rust/tests/head_ticket_verb.rs` and `head_request.rs`.

## Files

The footprint of phase 3 in `plan.md`.

## Steps

1. The caller tells `recipe_command` which build directory the step gets. `run_with_env` gives the release checks' one, as
   today. `run_answering_step` gives the worktree's `gate-` directory: made through no link, below the project's
   worktrees directory, and marked with `write_cachedir_tag`. If it cannot be made, or holds `.git`, the ticket
   fails by name.
2. The open handle returned is the one of that directory, so a trim reads it as in use while the step runs.
3. `head-request.v1.json` says which directory each verb uses; its text names the land directory today, which is wrong.
4. Tests: the existing ticket scene expects the `gate-` place. New, with real cargo and small trees that use a path crate
   outside the workspace: A fills the release checks' directory and B's worker directory, B is older, and B's ticketed
   step runs B's code; a second one compiles nothing. See it red before the change. The scenes with a shell host and no
   Cargo project stay green.

## Verify

`cargo test -p fgos-run-supervisor`, then `fgos coding test run --base <plan branch>`. Pass: green, no new red against the
plan branch.

## Rollback

Revert the phase commits. The verify then builds in the release checks' directory again.
