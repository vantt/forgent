# Phase 6: An urgent plan takes a lane by yield

Decision: D4 of `plans/discussions/ds-aozqmqwk5h-stop-wake-never-fire/DISCUSSION.md` (row p-fel4zoytbn, owner rule of
2026-11-21). Acceptance criterion 12 (`[debt-ok]`). Depends on phases 1, 3 and 4.

## Inputs

- `packages/supervision/rust/src/wake.rs`: admission, `held-no-lane` (a ready plan held because no lane is free),
  `CAPACITY_KINDS` (`lane-freed`).
- `packages/supervision/rust/src/keeper.rs` and `sources.rs` after phases 3 and 4 (sleep, passed-`until` start).
- `src/session-host/head-stop.mjs` after phase 1 (`--reason sleep` requires `--wake-at` today).
- `apps/fgos/src/wiring/supervision.rs`: the keeper's `HostStop` adapter, which runs in the watcher tick (not inside a
  confined head, D7).
- `core/skills/fgos-supervisor/SKILL.md` (never hand an urgent item to a busy lead).

## Footprint

`packages/supervision/rust/src/wake.rs`, `packages/supervision/rust/tests/wake.rs`,
`packages/supervision/rust/src/keeper.rs`, `packages/supervision/rust/tests/keeper.rs`,
`packages/supervision/rust/src/sources.rs`, `packages/supervision/rust/tests/sources.rs`,
`src/session-host/head-stop.mjs`, `test/session-host/head-stop.test.mjs`, `apps/fgos/src/wiring/supervision.rs`,
`core/skills/fgos-supervisor/SKILL.md`.

## Steps

1. Urgent means plan priority `P0`. When admission holds a `P0` plan `held-no-lane` and a running plan of lower
   priority has a live lead, admission picks the lowest-priority, most recently admitted such lead (one per tick) and
   asks the keeper's `HostStop` to sleep it with reason `yield`. No second pause mechanism: it is phase 3's sleep.
2. `session stop --reason yield`: like `sleep` (handoff written, placement keeps the sleep fields), with no
   `--wake-at`; the placement records `waitingOn: { kind: event, ref: lane-freed }` instead of a time. Only the
   keeper's host adapter passes it.
3. The `Plans` source projects a yielded lead's record as waiting on the `lane-freed` event; the keeper treats a
   `lane-freed` raised after the yield as clearing that wait, so the yielded lead is started again (phase 2 picks
   resume or fresh) once a lane frees, behind the urgent plan.
4. Supervisor skill: an urgent item is never given to a busy lead; the yield is the only way to take its lane.

## Verify

`cargo test -p fgos-supervision --test wake --test keeper --test sources` and
`node --test test/session-host/head-stop.test.mjs`. Pass: a `P0` plan held for lanes with a lower-priority live lead
yields that lead with reason `yield` and admits the `P0` plan on the next tick; no yield when the held plan is not `P0`
or no lower-priority lead exists; the yielded lead's record starts again after a `lane-freed`, never before.

## Rollback

Revert the phase commit; an urgent plan then waits for a free lane as today.
