# Fast-lane escalation: p-r43eqo5vk7 (temp-dir leak in /tmp)

**Outcome:** the plan is withdrawn from the fast lane before any code was written. No worktree or branch was made, so nothing needs to be kept. The row goes the full path.

## Why it is not small

The fast lane allows at most 6 files and no owner decision. The row's Done when asks for three things, and two of them exceed that limit:

1. "Each test that creates a directory under the system temp dir removes it when it ends, including when it fails."
   382 Rust test files (`rg -c 'std::env::temp_dir\(\)' --glob '**/tests/**'`) build directories under
   `std::env::temp_dir()` and never remove them. Every prefix the row names comes from such a helper:
   - `fgos-coding-verify-`: `domains/coding/rust/tests/verify.rs` `repo()`
   - `fgos-coding-verbs-`: `domains/coding/rust/tests/test_verbs.rs` `project()`
   - `fgos-identity-directory-`: `packages/identity/rust/tests/directory.rs` `state_root()`
   - `fgos-outside-text-`: `apps/fgos/tests/outside_text.rs` `temp_project()`
   - `fgos-context-engine-`: `apps/fgos/tests/context_engine.rs` `temp_project()`
   - `fgos_doctor_state_` (and `_home_`): `apps/fgos/tests/cli_tests.rs` `fresh_dir()`
   - `fgos-identity-mint-world-`: built from a format string; a literal search does not find it.
   Five of the named helpers alone are spread over 6 files, and there are 382 sites in total.
2. "The leaked directories on this machine are removed through one named door after the owner agrees." This needs an owner decision, which the fast lane does not allow.

## What already exists (prior art for the planner)

- The Node side is already covered. `scripts/run-tests.mjs` `withRunRoot` and `runSelectedTests` point TMPDIR at a
  per-run `fgos-test-run-*` root, remove it on exit, and sweep the roots of dead runs. `test/helpers/process-tmp-root.mjs`
  gives each test process an `fgos-tp-*` root that is removed at exit.
- The Rust side has no equivalent. `cargo test` launched by `fgos coding test run` (`domains/coding/rust/src/test/run.rs`),
  by the release check, or by hand (rung 3 of the compile loop) inherits the machine's TMPDIR. Some crates already
  use the `tempfile` crate (agent-context-engine, semantic-search, workflow, documentation), whose `TempDir` removes
  itself on drop.

## Shapes for the full path (to decide there)

- A. A per-run TMPDIR root around every launched `cargo test`, the same mechanism as `withRunRoot`. It covers the
  launched runs in a few files but not a hand-run `cargo test -p`, and on its own it does not meet the row's
  per-test clause.
- B. Move the Rust test helpers onto a self-removing temp dir (`tempfile::TempDir`, or one shared test-support
  helper), crate by crate. This meets the per-test clause; it is wide but mechanical.
- C. A named cleanup door for the leaked directories that already exist (needs the owner's yes, per the row's Notes).
