# Phase 1: Check the scope beside the registry

Capability: code:implement

## Inputs

- `plan.md` of this directory: Acceptance criteria and Design.
- `apps/fgos/src/wiring/doctor/mod.rs`: `registry()` and the test
  `the_registry_the_host_embeds_parses_and_lists_exactly_the_adapters_the_host_has`.
- `packages/distribution/rust/src/doctor.rs`: `Scope` and `RegistryRow`.
- `test/rust-host/closing-block.test.mjs`: the case that starts `init lists each failing check with its fix`.

## Files

- `apps/fgos/src/wiring/doctor/mod.rs`
- `test/rust-host/closing-block.test.mjs` (a comment only)
- `packages/git/contracts/mutation-census.v1.json` (generated, only if regeneration changes it)

## Steps

1. Beside the registry tests in `mod.rs`, add one test that calls `registry()`, finds the row
   `main-checkout-hook-wired` and asserts its scope is `Scope::Release`. The test name says in plain words that the row
   an init is proven to stop on is a release row. The assertion message says that
   `test/rust-host/closing-block.test.mjs` fails this row to prove that init stops, and that both tests must move to
   another release row if this scope changes.
2. In the closing-block case, extend the comment above the hook setup: the row must be a release row, and a test in
   `apps/fgos/src/wiring/doctor/mod.rs` checks that. Change no assertion.
3. Commit, then see the test fail: set the scope of that row to `project` in
   `packages/distribution/contracts/doctor-registry.v1.json`, run the new test and keep the red output. In the same state
   run `fgos coding test plan --base HEAD --json` and keep `crates.tests`. Undo the scope change with an edit and check
   that `git status` no longer lists the registry.
4. Run the project's `verify.regenerate.run` (`.fgos/config.yaml`) and commit what it changed.

A worker that may not commit does step 3 before handing over and leaves the commits to the runner; `crates.tests` then
also reflects its other edits, so the lead repeats that one command on the committed tree.

Write no plan id, phase number or decision label in code comments or test names.

## Verify

- `cargo clippy -p fgos --all-targets` is clean, and `cargo test -p fgos <the new test's name>` runs one test and passes.
- `fgos coding test run --base <branch point>` shows no new red. It runs the closing-block test, because that file itself
  changed. The test builds and starts a fixture release; if the worker's cage cannot run it, the worker says so and the
  lead gets it from the closing gate `fgos release check --worktree <path>`.

## Rollback

`git revert` of the phase commit.
