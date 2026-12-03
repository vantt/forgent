# Phase 1: Event-store faults typed and throttled

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-uys2d2jgrm`, `p-pn4q63tcf5`, `p-duxnm52lzh` (part 2,
the throttle; part 1 landed in `42ec122c5a`).

## Inputs

- `plan.md` Outcome 1, criterion 1; the three rows under `plans/backlog/` (Done when).
- `apps/fgos/src/wiring/events.rs:484,495` (substring match on `refusal.message`), tests at about 750-764.
- `packages/event-store/rust/src/walk.rs:11-12` `git_error` flattens the cause into detail text (test at about 443);
  `packages/event-store/rust/src/errors.rs` (only `code` and `detail`); `packages/event-store/contracts/result-codes.v1.json`.
- `packages/durable-file/rust/src/lib.rs:442-453` `sweep_stale_temps` (`remove_file(...)?` at 452 does not tolerate
  `NotFound`), called under the append lock from `packages/event-store/rust/src/identity.rs:71-73`; test file
  `packages/durable-file/rust/tests/install.rs:305-322`.
- `packages/observe/rust/src/invocation_fault.rs:236-255` `record_with` (the host's writer, via
  `apps/fgos/src/invocation_doors.rs:121,388`), which only caps the file (147-214); its inline tests near 520;
  `test/event-store/triggers.test.mjs`.

## Files it may write

`packages/event-store/rust/src/errors.rs`, `packages/event-store/rust/src/walk.rs`,
`packages/event-store/contracts/result-codes.v1.json`, `apps/fgos/src/wiring/events.rs`,
`packages/durable-file/rust/src/lib.rs`, `packages/durable-file/rust/tests/install.rs`,
`packages/observe/rust/src/invocation_fault.rs`, `test/event-store/triggers.test.mjs`, and its report.

## Steps

1. Carry the config-race cause as a typed value from `walk.rs` through `errors.rs` (a cause field or a code variant,
   declared in `result-codes.v1.json`); make `events.rs` match it and delete the substring match. Keep the typed cause
   on the event-store side (no change in `packages/git`).
2. Name the sweep race (a temp renamed by another writer between `read_dir` and `remove_file`, or the test's temp
   layout) and make the sweep tolerate `NotFound`; prove two sweeps of one directory with a vanishing temp never fail.
3. Throttle identical faults in `record_with`: at most one record per interval for the same fault key, with the count
   kept. One proof in `invocation_fault.rs`; extend `triggers.test.mjs` for the trigger path.

## Verify

`cargo test -p fgos-event-store -p fgos-durable-file -p fgos-observe -p fgos`; `node --test
test/event-store/triggers.test.mjs`. Pass condition: criterion 1.

## Rollback

Revert the phase's merge commit.
