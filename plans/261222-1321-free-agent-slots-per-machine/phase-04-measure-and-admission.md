# Phase 4: Measure job and admission on the pool

The scheduler measures every minute, the level moves, and every door that starts an agent asks the pool. Wires phases 1
and 2. Criteria 2, 4, 5 and 9 on the running system. Decisions D2, D3, D4, D6.

## Inputs

- `plan.md` "Design choices" 1 to 9; the APIs phases 1 and 2 left (`lanes.rs`, `machine_capacity.rs`, `machine_level.rs`,
  `facts.rs`).
- `apps/fgos/src/wiring/supervision.rs`: `HostAdmission::capacity`, `resource_hold`, `start_hold`, `KeeperSnapshot`,
  the fast-lane call of `ready_plan_hold`, `run_slots`, `Verb::Heartbeat`, `PRESENCE_SUBCOMMANDS`.
- `packages/supervision/rust/src/wake.rs` (`Capacity`, `Admission`, the admission loop, `ready_plan_hold`),
  `keeper.rs` (`Caps`, `decide`), `sources.rs` (`collect_records`).
- The wiring set of a verb: `git show --stat 9c37e2e537`.
- `docs/platform/packaging-distribution/contracts/setup-doctor-registry.md` (section 3) before the doctor row.

## Files this phase may write

The footprint cell of row 4 in `plan.md`; nothing else.

## Steps

1. Config: add `workerSlots.diskPressureLow` (30), `workerSlots.diskPressureHigh` (45), both percent, and
   `workerSlots.levelStepSec` (600), global-only, to the standard and the schema. Reword `ceiling` (the start level, and
   the worker limit when pressure is not measured) and `supervisor.maxLeads` (the project's own cap over the machine's
   level). Update the config fixtures.
2. Add `fgos presence measure` beside `heartbeat`, with its manifest, route and version-vector entries. It takes its job
   lock, then the machine's `lane-door` lock for the read-decide-write: skip when another project's sample is less than
   50 s old; write the hardware facts when missing or changed; append a sample (pressure, free RAM and disk, seats by
   kind); compute thresholds with `learn_thresholds` from the machine's standard runs, then `next_level`; write the
   level. Unreadable pressure writes a sample with nulls and leaves `measuredAt` alone.
3. Add the built-in job row `measure` (`fgos presence measure`, every 60 s, no switch) to `scheduler.builtinJobs`.
4. `Capacity` gains the number of head seats free for this project; `ready_plan_hold` holds `held-no-lane` on it minus
   this wake's reservations. The fast-lane door uses the same function. In fixed mode the number is the free worker
   seats, as today.
5. When a plan or planner is held for a seat, the host writes the project's head waiting marker, fresh for three watcher
   intervals; it removes the marker when nothing of the project waits for a seat. A plan held by `maxLeads`, a block or
   a floor is not waiting for a seat and leaves none.
6. The keeper: `start_hold` asks the pool by kind (lead and planner a head seat, a capability a worker seat, any other
   head none), also for a running plan's own lead, whose `maxLeads` slot stays unjudged as today. A start refused
   `lane-pool-full` is a hold, not a failed start. `Caps.starts` counts only starts that take a seat, so a full pool
   never blocks a shaper or the supervisor.
7. `fgos slots` keeps its fields and adds the mode, the level, when it last changed, the thresholds in use, heads and
   workers held, seats by project and the waiting projects.
8. Doctor row `machine-pressure-readable` (owner `rust:supervision`, machine scope): on Linux it warns when the pressure
   files cannot be read and names the fallback; elsewhere it passes and says the machine uses the fixed seats. Then the
   docs: supervision spec (admission, the level, decision history), scheduler spec (the row), the doctor documents, the
   `fgos slots` reference, and the changelog fragment.

## Tests

- `wake.rs`: a project behind another in the order is held `held-no-lane` and leaves a marker, and is admitted once the
  other has its seat; reservations of one wake still count.
- `keeper.rs`/`sources.rs`: a full pool holds a lead start and a worker start and lets a shaper start.
- `supervision_verbs.rs`: `presence measure` writes one sample and a level, a second project within 50 s writes none, and
  30 prepared runs change the thresholds; `slots` shows the level. Extend the existing `slots` test.
- `scheduler_verbs.rs`: the job table lists `measure`.

## Verify

```bash
cargo test -p fgos-supervision
cargo test -p fgos-config
cargo test -p fgos --test all slots
cargo test -p fgos --test all presence
node --test test/rust-host/command-routes.test.mjs test/architecture.test.mjs
fgos coding authority check --diff <branch point>
fgos coding test run --base <branch point>
```

Tests that skip under confinement run in the lead's closing gate; say in the return note which ones skipped.
Pass: all green.

## Rollback

Revert the phase commit. Without the job, the level expires after 10 minutes and the pool returns to fixed mode.
