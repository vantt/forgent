# Phase 11: A dead user manager is reported

Hold (written as a hold, not a park: a parked phase blocks admission of the whole plan, backlog p-qo6dsjzbfu): do not start until tier-8 phases 2 and 8 (`261204-0825`) have landed; they write `packages/supervision/rust/src/watcher.rs`, `tests/watcher.rs`, `core/watcher/` and `packages/supervision/rust/**`.

Capability: `code:implement`. Wave 1. The lead lifts it, with a land that sets the row to `ready`, once both have
landed. Row: `p-qetjbjkmwr` part 2 (part 1 is an owner pick; part 3 is phase 7). The row stays open.

## Inputs

- `plan.md` Outcome 11, criterion 11; the row's Done when, part 2.
- The doctor's `no-user-manager` reading (`apps/fgos/src/wiring/doctor/run_supervisor.rs` near 1020; read only, reuse
  its reading through the port it already uses, do not copy it).
- `packages/supervision/rust/src/watcher.rs` (tick and action table, as tier-8 phase 2 left it), `tests/watcher.rs`,
  `core/watcher/` (event kind definitions).

## Files it may write

`packages/supervision/rust/src/watcher.rs`, `packages/supervision/rust/tests/watcher.rs`, `core/watcher/**`, its report.

## Steps

1. On each tick while any head is alive, read whether the user manager is present; when it is gone, raise one event
   (deduplicated until it returns) whose action wakes the supervisor and names the doctor row and its root command.
2. Tests: gone with a live head raises once; gone with no live head raises nothing; back clears it.

## Verify

`cargo test -p fgos-supervision --test watcher`. Pass condition: criterion 11.

## Rollback

Revert the phase's merge commit.
