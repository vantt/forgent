# Phase 7: Read-only check at session start and before land

Parked: owner answer q-bymeisyqf3, this plan is run by fg-server, not fg-server2, so its lead here was stopped; lifts: secretary

Capability: `code:implement`. Wave 4, after phase 4. Runs beside phase 6.

## Inputs

- Phase 4's `check` op and the function behind it in `apps/fgos/src/wiring/outside_text.rs`. Call the function
  in-process, never by spawning the route.
- `apps/fgos/src/wiring/session_rotation_hook.rs`, the SessionStart hook. Its hand-opened path composes through
  start-context near line 358. Find the start of the hook output for every session there.
- `apps/fgos/src/wiring/supervision.rs`, the land command build (`"land" => Verb::Land(...)` near line 283). Find the
  point before the merge slot where a warning can be printed without changing the outcome. If the land use case
  prints warnings only from the supervision crate, widen by that crate's warning hook through
  `fgos supervisor widen` (a direction, not an owner question).
- `apps/fgos/tests/outside_text.rs` (created by phase 4).

## Files it may write

`apps/fgos/src/wiring/session_rotation_hook.rs`, `apps/fgos/src/wiring/supervision.rs`,
`apps/fgos/tests/outside_text.rs`.

## Steps

1. SessionStart: when `check` finds changed or unheld units, append one line per unit to the hook context (tool, file,
   bytes, digest), then one line: `run fgos init to hold them`. Nothing is printed when the check is clean. A check
   error is one line naming it and never fails the hook.
2. Before land: the same lines as a warning in the land output (human and `--json` as a `warnings` entry). The land
   outcome never changes.
3. **Tests** (extend `apps/fgos/tests/outside_text.rs`): a re-written GitNexus block in a fixture produces the hook
   line and the land warning; a clean fixture produces neither; a land with a changed block still lands.

## Verify

`cargo test -p fgos --test outside_text` and the existing session-hook and land tests
(`cargo test -p fgos --test cli_tests`) green. Pass: green.

## Rollback

Revert the phase merge.
