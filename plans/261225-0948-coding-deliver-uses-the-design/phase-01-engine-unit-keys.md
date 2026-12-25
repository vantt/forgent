# Phase 1: the engine reads unit persona and verify

Capability: code:implement.

**Read:** `packages/workflow/rust/src/admission/port.rs` (`activity_unit_of`), `src/definition/{guide,validate}.rs`,
`src/propose/mod.rs` (slice-verify-missing, the `--verify` in commands), `packages/execution/rust/src/run_request/mod.rs`,
`packages/execution/rust/src/loops/verify.rs`, `docs/platform/workflow/spec.md`.

**Files:** the phase row's footprint.

## Steps
1. Before design, `git log -S'activity_unit_of'` and `-S'slice-verify-missing'`; record what is reused.
2. `activity_unit_of` answers `persona` and `verify` from the pinned definition, also without a pattern.
3. The run request applies them to the unit; a caller's own `--persona`/`--verify` (unconfined sessions) still wins.
4. `propose` neither requires nor prints a slice verify for an activity that declares `unit.verify`.
5. Loading refuses unread keys of operations, activities and activity `unit`; check every packaged workflow first.
6. Update `definition-syntax.md` and the workflow spec with a decision entry.

**Verify:** `cargo test -p fgos-workflow -p fgos-execution` and `fgos coding test run --base <branch point>`.

**Rollback:** revert the phase branch.
