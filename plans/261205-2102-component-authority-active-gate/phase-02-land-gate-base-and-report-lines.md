# Phase 2: Land gates get the base commit and carry report lines into the outcome

Parked: its footprint overlaps open phases 8-9 of plan 261205-1653-stabilize-speed-resources-and-flaky-tests (packages/supervision/rust/src/land.rs, .fgos/config.yaml); lifts: that plan reaching done.

Capability: `code:implement`. Decisions: D1 (compare base with head), D4 (the land outcome lists a new valid
`exceptions` line).

## Inputs

- `packages/supervision/rust/src/land.rs:1367-1406` `run_gates`: placeholders `{tests}` and `{plans}`; a gate is
  a shell command run in the candidate worktree, pass or fail with a log.
- `land.rs:136` `LandOutcome` (no field for what a gate reports); `apps/fgos/src/wiring/supervision.rs` renders it.
- `land.rs:52-56` documents the placeholders; `core/config-standard/land.yaml` documents `land.gates`.
- Plan `261205-0611` changed this file (phases 1 and 2); this plan is `blockedBy` it, so start from its landed state.

## Files it may write

As in the phase table row 2.

## Steps

1. Add the `{base}` placeholder: the trunk commit the candidate is built on (the target tip the land merges onto, for a
   branch land and for a paths land alike), shell-quoted. A gate whose run text has `{base}` always has a value.
2. Add gate report lines: a line a gate prints on stdout starting with `land-report: ` is collected, in order, and
   returned in a new `LandOutcome.gate_reports: Vec<String>` (rendered as `gateReports` by
   `apps/fgos/src/wiring/supervision.rs`). Nothing else in the output changes meaning; a failing gate keeps today's
   refusal and log.
3. Document both in `land.rs`'s doc comment and in `core/config-standard/land.yaml`'s gate doc line.
4. Tests in `packages/supervision/rust/tests/land.rs` (the owning proof of `run_gates`): a gate using `{base}` receives
   the target tip for a branch land and for a paths land; a gate printing two `land-report:` lines yields both in the
   outcome; a refused land keeps today's refusal.

## Verify

`cargo test -p fgos-supervision --test land` passes; `cargo fmt --all --check` clean.

## Rollback

Revert the phase commit; no gate uses `{base}` until phase 7.
