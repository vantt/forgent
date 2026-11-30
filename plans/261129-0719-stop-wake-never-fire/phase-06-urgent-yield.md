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

## Outcome (2026-11-30): closed without landing code; criterion 12 is named debt

The unit's branch `stop-wake-never-fire/p06` (commit `27f1659314`, kept unlanded as evidence) built steps 1 to 4 as written, and its tests passed. The independent review found the design's premise does not hold, so the code was not landed:

- **A lead's yield frees no lane.** A lane is a seat held by a running worker (`packages/run-supervisor/rust/src/lanes.rs`; run-supervisor spec §5.4: a head session takes no lane). Stopping a lead leaves its workers in their seats, so the `P0` plan stays `held-no-lane` on the next tick and another lower-priority lead is yielded each tick until some worker ends.
- **Admission already gives a freed lane to the `P0` plan first** (priority order), so even with "one yield outstanding" the yield gains nothing for `held-no-lane`.
- **What a lead yield does free is a `maxLeads` slot,** and admission checks `held-max-leads` before `held-no-lane`, so the hold the yield could actually lift is never the one that triggers it.
- **A yielded lead waits on a `lane-freed` event that can be consumed** while the keeper holds its restart (start cap, max leads), so it can be stranded with no alert.

Kept: the owner rule of row p-fel4zoytbn, "an urgent item is never given to a busy lead", goes into the supervisor skill in phase 8 as text, without a yield.

Named debt (closing report, backlog row through the secretary): an urgent plan that waits behind running work. A design first decides which hold a yield answers (`held-max-leads`, where a lead slot is what is short) and what the woken lead waits on (state, such as a free slot, never a consumable event).
