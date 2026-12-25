# Phase 1 report: check the scope beside the registry

## Changes

- `apps/fgos/src/wiring/doctor/mod.rs`: new test `the_row_an_init_is_proven_to_stop_on_is_a_release_row`.
- `test/rust-host/closing-block.test.mjs`: one comment line; no assertion changed.

## Criteria

| criterion | state |
|---|---|
| 1 | proven: green with the real row, red with a project row |
| 2 | not measured: the sandbox refused the scratch clone |
| 3 | not run: assertions untouched, the test itself is unproven here |

## Criterion 1

Red, while the test looked up `workflow-case-bindings`:

```
running 1 test
test wiring::doctor::tests::the_row_an_init_is_proven_to_stop_on_is_a_release_row ... FAILED
thread 'wiring::doctor::tests::the_row_an_init_is_proven_to_stop_on_is_a_release_row' (24836) panicked at apps/fgos/src/wiring/doctor/mod.rs:635:9:
assertion `left == right` failed: test/rust-host/closing-block.test.mjs fails the row workflow-case-bindings to prove that init stops; if its scope changes, move that case and this test to another release row
  left: Project
 right: Release
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 828 filtered out
```

Green, with the real row id (`cargo test -p fgos --bin fgos the_row_an_init_is_proven_to_stop_on_is_a_release_row`):

```
running 1 test
test wiring::doctor::tests::the_row_an_init_is_proven_to_stop_on_is_a_release_row ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 828 filtered out
```

`cargo test -p fgos --bin fgos wiring::doctor::tests`: 10 passed, 0 failed.

## Criterion 2

No `crates.tests` list was measured in this run. Creating the scratch clone needed approval the sandbox did not give,
and `fgos coding test plan` in the worktree was refused too. Nothing was created, so there is no clone to delete.

The only figure available is the plan's own, from `plan.md`, Facts, measured on `base` by the planner and the reader,
not by this run: `crates.tests` listed `fgctl`, `fgos`, `fgos-distribution` and `fgos-event-store`.

## Other checks

- `cargo clippy -p fgos --all-targets`: finished. One warning, unused import `PathBuf` at
  `packages/supervision/rust/src/queue.rs:22`, a file this change does not touch.
- `verify.regenerate.run`: ran; `git status` afterwards showed only the two files above.
- `fgos coding test run --base 4d213ad7cc`: refused by the sandbox.
- `closing-block.test.mjs` was not run directly either: its fixture runs
  `cargo build --release --locked --workspace`, which this assignment rules out.

## Left for the lead

- `fgos release check --worktree <path>` for criterion 3 and the no-new-red answer.
- The criterion 2 repeat (commands in `plan.md`, Facts), from a seat that may clone.
