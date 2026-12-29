# Phase 2: The gate directory holds one tree's crates

Capability: `code:implement`. Implements Approach 5 and criterion 4.

## Inputs

- `plan.md` (Facts, Approach 5).
- `packages/run-supervisor/rust/src/head_request.rs`: `recipe_command` (it sets `CARGO_TARGET_DIR` and returns the open
  handle of the directory), its callers `run_answering_step` and `run_with_env`,
  and `run_side_by_side`.
- `packages/run-supervisor/rust/tests/head_ticket_verb.rs` and `head_request.rs`
  (`release_checks_carry_the_dedicated_release_cargo_target_never_the_land_target`).

## Files

The footprint of phase 2 in `plan.md`.

## Steps

1. New module `head_request/build_tree.rs` with one function: given the directory, the tree, the step's environment and
   the log, it answers a guard (the shared lock and the open directory handle the trim reads as in use) or a named error.
2. Lock file and record lie beside the directory, never in it. Same tree: take the shared lock, read the record, go on.
   Another tree: exclusive lock, clear, write the record, then the shared lock, and read the record again; if a third tree
   came in between, start over. The wait is bounded, writes one line to the log, and ends in `build-directory-busy` with
   the holder's process.
3. The record holds the canonical path, device and inode of the tree. It is removed before a clear and written after it,
   so a crash in between leads to another clear.
4. The clear: mark the directory with `write_cachedir_tag`; `cargo metadata --locked --offline` lists the crates whose
   `source` is null; `cargo clean --locked -p <each>` for every profile directory that holds output (`debug` is `dev`), the
   directory named by the variable. If any of it fails, or output lies under a target triple, or the tree has no root
   `Cargo.toml`, clear the whole directory, then make it again and open the handle on the new one. An empty directory
   needs no clear.
5. If the whole clear fails, answer `build-directory-not-cleared` with cargo's last line. The step does not run, and the
   ticket is `failed` with that code. Name both codes in `head-request.v1.json`, and correct its text about the directory.
6. `recipe_command` calls it whenever it is given a directory. The lock's descriptor is passed on to the step's processes,
   through `systemd-run --scope` too, so it is held until the last of them ends.
7. Tests with real cargo and small trees, each with a path crate outside the workspace: A fills the directory and B is
   older, B's step runs B's code; a second step for B compiles nothing; an unfinished clear is repeated; two trees wait for
   each other, also after a whole clear; two checks of one tree overlap; a killed supervisor whose child lives keeps
   another tree out; an untagged directory is cleared; a stale `Cargo.lock` is not rewritten; both refusals leave no trace
   of the step. See the first one red before the change. The scenes with a shell host and no Cargo project stay green.

## Verify

`cargo test -p fgos-run-supervisor`, then `fgos coding test run --base <plan branch>`. Pass: green, with no new red
against the plan branch.

## Rollback

Revert the phase commits. The two files beside the directory are ignored by the older code.
