# Phase 7: Tests leave no temp dirs and the suite says so

Capability: `code:implement`. Wave 1. Rows: `p-olifa4mlty` (the Rust half; the Node half is done in `fa7d05f39c` and
`1c942491f6`), `p-msgissf743` (merged into it), `p-pbebee63t6`; `p-qetjbjkmwr` part 3 (`/tmp/fgos-release-*`).

## Inputs

- `plan.md` Outcome 7, criterion 8.
- `scripts/run-tests.mjs`: `leftoverTempPrefixes` near 390 (counts only `fgos-*`), the leftover check near 651 and
  713-722, `sweepDeadRunTemps` near 518, the `.fgos` witness and `allowedFgosMutations` near 551 and 747;
  `scripts/run-rust-dev-host.mjs` near 142 (the dev door writes `.fgos/runtime/dev-host`; read only).
- Rust tests and helpers that make temp dirs by hand and leave them (the leftover prefixes `es-read-head-bin-*`, `srh*`,
  `hc*`, `rot-*`, `mbx-bind-*`, `fgos-release-*` in `plans/reports/lead-supervisor-261202-2200-tmp-r-quota.md`):
  `packages/run-supervisor/rust/tests/support/herdr.rs` near 35, `packages/run-supervisor/rust/tests/release_slot_step.rs`,
  `packages/run-supervisor/rust/src/head_client.rs`, `packages/event-store/rust/tests/read_head_children.rs` near 24
  (removes at start, not at end), `apps/fgos/src/wiring/mailbox_identity.rs`, `apps/fgos/src/wiring/session_rotation_hook.rs`,
  `packages/session-host/rust/src/rotation/`.
- `test/scripts/run-tests.test.mjs` (already fakes witness records).

## Files it may write

The files named above except `run-rust-dev-host.mjs` and the report under `plans/reports/`, plus its own report.

## Steps

1. Each named Rust test removes its temp dir on success and failure (a drop guard, or the crate's existing temp helper
   where it has one). Run each crate's tests and show no new entry in the temp root.
2. Widen the leftover check to the prefixes tests use (derive them from the run's own temp root, not a hand list where
   possible); it counts only entries created during the run.
3. The witness does not count the dev door's own run directories under `.fgos/runtime/dev-host/` (the decision between
   the row's two rules: that directory is runtime state the dev door creates and prunes itself).
4. Tests for steps 2 and 3 in `run-tests.test.mjs`.

## Verify

`node --test test/scripts/run-tests.test.mjs`; `cargo test -p fgos-run-supervisor -p fgos-event-store -p
fgos-session-host` and `cargo test -p fgos mailbox_identity session_rotation_hook` with `TMPDIR` set to an empty
directory, which is empty afterwards. Pass condition: criterion 8.

## Rollback

Revert the phase's merge commit.
