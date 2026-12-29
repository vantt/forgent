# Phase 3: Rerun over the branch's selection

Capability: `code:implement`. Criterion 3.

## Inputs

`domains/coding/rust/src/cli.rs` (`test_verb`), `test/plan.rs` (`plan`, `select_for`), `test/cargo.rs` (`job_args`).
The branch-point run already gets the branch's `FGOS_VERIFY_CHANGED_FILES` (`verify.rs`, `Offer`).

## Steps

1. Read that file before the verify contract variables are removed from the environment.
2. When `FGOS_TEST_ONLY_NAMES` is non-empty, the base does not differ from the tree and the file lists paths: plan from
   those paths (same `select_for`) instead of "the whole suite". Missing map or unreadable list: whole suite, as today.
3. A crate that exists only on the branch is not in the merge base's graph and must not reach `cargo -p`.

## Tests

In `domains/coding/rust/tests/test_verbs.rs`, extend the run proofs: two crates, names set, base equals HEAD, list names
one crate: the cargo child gets `-p <that crate>`; no names: `--workspace`; a path of a crate absent here: ignored.

## Verify

`cargo test -p fgos-coding`
