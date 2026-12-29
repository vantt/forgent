# Phase 2: The gate directory holds one tree's crates

Capability: `code:implement`. Implements Approach 5 and criterion 4.

## Inputs

- `plan.md` (Facts, Approach 5).
- `packages/run-supervisor/rust/src/head_request.rs`: `recipe_command` (it sets `CARGO_TARGET_DIR` and returns the open
  handle of the directory), its callers `run_answering_step` and `run_with_env`.
- `packages/run-supervisor/rust/tests/head_ticket_verb.rs` and `head_request.rs`
  (`release_checks_carry_the_dedicated_release_cargo_target_never_the_land_target`).

## Files

The footprint of phase 2 in `plan.md`.

## Steps

1. New module `head_request/build_tree.rs` with one function: given the directory, the tree, the step's environment and
   the log, it answers the locked handle or a named error.
2. Take an exclusive lock on the open directory handle, the one the caller already keeps until the child ends. A
   wait writes one line to the log.
3. The record is one file in the directory holding the canonical path of the tree. Same path: done. The path is enough,
   because a worktree made again at the same path has files newer than any artifact.
4. Otherwise remove the record first. A directory with no build output needs no clear. For each profile directory that
   holds a `.fingerprint`, run `cargo clean --workspace --profile <name>` in the tree with this target directory
   (`debug` is `dev`), bounded in time. If any fails, or an output sits under a target triple, run `cargo clean` on the
   whole directory. Then write the record. A tree with no `Cargo.toml` at its root skips the workspace clear and takes
   the whole one.
5. If the whole clear fails, answer `build-directory-not-cleared` with cargo's last line. The step does not run, and the
   ticket is `failed` with that code.
6. `recipe_command` calls it whenever it is given a directory, so release checks, stage and a ticketed verify share one
   rule. The trim still reads the open handle as in use.
7. Tests with real cargo and two small trees: A fills the directory and B is older, B's step runs B's code; a second
   step for B compiles nothing; a record without a finished clear is cleared again; two steps at once run one after the
   other; a directory that cannot be cleared gives the named refusal and the step leaves no trace. See the first one red
   before the change. The scenes with a shell host and no Cargo project stay green.

## Verify

`cargo test -p fgos-run-supervisor`, then `fgos coding test run --base <plan branch>`. Pass: green, with no new red
against the plan branch.

## Rollback

Revert the phase commits. The record file is ignored by the older code and goes with the next clear.
