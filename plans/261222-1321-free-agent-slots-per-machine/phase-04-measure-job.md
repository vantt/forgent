# Phase 4: Measure job and its settings

The scheduler measures the machine every minute and the level file moves. The seats of workers and heads follow it from
here on (phase 1); admission and the keeper from phase 5. Criteria 2, 5 and 9. Decisions D2, D6.

## Inputs


- `plan.md` "Owner amendments" and "Design choices" 1 to 11; the APIs phases 1 and 2 left (`lanes.rs`, `machine_capacity.rs`, `machine_level.rs`,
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

1. Config: add `workerSlots.diskPressureLow` (30) and `workerSlots.diskPressureHigh` (45), both percent, global-only, to
   the standard and the schema. Reword `ceiling` (the start and lowest level, and the worker limit when pressure is not
   measured). Update the config fixtures.
2. Add `fgos presence measure` beside `heartbeat`, with its manifest and route entries. It takes its job lock, then
   the machine's `lane-door` lock, and under it: collect this project's inbox (`machine_capacity.rs`), always, because
   `runs.jsonl` is shared by every project and is rewritten; stop when
   another project's sample is less than 50 s old; write the hardware facts when missing or changed; append a sample
   (pressure, free RAM and disk, seats by kind); compute thresholds with `learn_thresholds` from the machine's standard
   runs; ask `next_level`, where "refused a fresh waiter" means a fresh marker refused *by the level*; write the level.
   Unreadable pressure writes a sample with nulls, sets `unreadableSince` when it is empty, and keeps the old number.
   Rules that go with it:
   - **Short hold.** A taker waits 5 seconds for the door and a head is then refused. So the pressure, the RAM and disk
     facts, the hardware, the settings and the thresholds (from `runs.jsonl` as the last pass left it) are read and
     computed before the door; under it only the collect, the seats, the markers and the writes. The job takes its own job
     lock with one try and leaves when it is held; when the door stays busy for 5 seconds it ends the pass, writes
     nothing, leaves the inbox for the next one and exits 0 with that answer.
   - **The record.** Always write the level `next_level` returns, which may be lifted to a raised start level although
     the pressure is unknown; with no level returned write no `level.json`. `measuredAt` moves on every pass,
     `changedAt` only when the level changed, and a readable pressure clears `unreadableSince`.
   - **Unknown is never 0.** When a pool cannot be read the level does not move. A run record without CPU seconds is left
     out of `learn_thresholds`.
   - Markers carry milliseconds, `next_level` and the level record seconds.
   - The answer (`--json`) names the sample, the thresholds used, the level before and after and the reason.
3. Add the built-in job row `measure` (`fgos presence measure`, every 60 s, no switch) to `scheduler.builtinJobs`.
4. Doctor row `machine-pressure-readable` (owner `rust:supervision`, machine scope): on Linux it warns when the pressure
   files cannot be read, or when the last measurement (the last sample, not `level.json`) is older than 10 minutes, and names the effect; it is a pointer row that names `fgos presence measure` and never fails; elsewhere it passes and says the machine uses the fixed seats. Raise the
   pinned row count (119 today) in `apps/fgos/src/wiring/doctor/mod.rs` and in the how-to. Render the how-to tables with
   `node scripts/render-doctor-howto-tables.mjs`, never by hand. Then the docs: scheduler spec
   (the row) and the doctor documents.

5. Give section 5.4 of `docs/platform/run-supervisor/spec.md` its old heading back, `### 5.4 Lane pool (top-level worker seats)`:
   two links of the session-host spec point at it. Its text stays.

## Tests

Name the new tests of `supervision_verbs.rs` with `presence`, so the filter below finds them.

- `supervision_verbs.rs`: `presence measure` writes one sample and a level; a second project within 50 s writes no sample
  but its inbox is still collected; 30 prepared runs change the thresholds in the answer; a readable pressure clears `unreadableSince`; a door held by
  another process ends the pass with the inbox kept; a third lead refused at L = 4 with a seat
  free raises L, a waiter refused only by the order does not. The two level cases must not depend on how busy the host is: test the
  decision as a function that takes the reading as an argument (a unit test in `supervision.rs`), with no test-only switch.
- `scheduler_verbs.rs`: the job table lists `measure`.

## Verify

```bash
cargo test -p fgos-config
cargo test -p fgos --test supervision_verbs presence
cargo test -p fgos --test scheduler_verbs
cargo test -p fgos doctor
node --test test/rust-host/command-routes.test.mjs test/architecture.test.mjs test/setup/doctor-registry.test.mjs test/setup/checks-doctor-config.test.mjs
node scripts/doc-health.mjs
fgos coding authority check --diff <branch point>
fgos coding test run --base <branch point>
```

Tests that skip under confinement run in the lead's closing gate; say in the return note which ones skipped.
Pass: all green.

## Rollback

Revert the phase commit and delete `<stateRoot>/capacity/level.json` on a machine that already measured: with no level
the pool is in fixed mode.
