# Phase 5: Admission on the pool

Every door that starts a lead, planner or worker asks the machine's pool. Criteria 4 and 5 on the running system.
Decisions D3, D4, D6.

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

The footprint cell of row 5 in `plan.md`; nothing else.

## Steps

1. `Capacity` gains the number of head seats free for this project. `ready_plan_hold` holds `held-no-lane` on it minus
   this wake's reservations and minus this machine's running plans whose lead is due but has no seat yet. The fast-lane
   door uses the same function. In fixed mode the number is the free worker seats, as today.
2. On every keeper run the host sets this project's head markers to exactly the head roles that are held for a seat or a
   floor in that run, or are launching: new ones are written, kept ones refreshed for three keeper intervals with their
   first `since`, all others deleted. So a withdrawn plan, or a start that fails for any reason but `lane-pool-full`,
   gives its turn up. The supervisor that takes the seat deletes its own marker (phase 1). A plan held by `maxLeads` or a
   block leaves none.
3. In `keep.rs`, a run whose events wake nobody, in a project that has a head marker (fresh or expired), calls an entry of
   the wake door that runs admission and the keeper but never `decide`, so it cannot start or replace a supervisor.
4. The keeper: `start_hold` asks the pool by kind (lead and planner a head seat, a capability a worker seat, any other
   head none), also for a running plan's own lead, whose `maxLeads` slot stays unjudged as today. A start refused
   `lane-pool-full` is recorded as a hold, does not count toward `max_rounds` (a standing-order planner has one round),
   and the loop goes on with the next decision. `Caps.starts` counts only starts that take a seat, so a full pool never
   blocks a shaper or the supervisor.
5. `fgos slots` keeps its fields and adds the mode, the level, when it last changed and was last measured, the thresholds in use, heads and
   workers held, seats by project and the waiting projects.
6. Reword `supervisor.maxLeads` (the project's own cap over the machine's level). Then the docs: supervision spec
   (admission, the level, decision history with the owner amendments), the `fgos slots` reference and manifest text, and
   the changelog fragment.

## Tests

- `keeper.rs`: with a head marker and no open event, a keeper run admits the held plan once a seat is free; the same
  after the marker expired, and after a floor hold cleared. With an open `review-due` event it starts no supervisor. A `lane-pool-full` start leaves a hold, costs no round, and the next decision still runs. A start
  refused `lease-refused` and a withdrawn plan each lose their marker.
- `keeper.rs`/`sources.rs`: a full pool holds a lead start and a worker start and lets a shaper start.
- `wake.rs`: reservations of one wake still count, and a due lead without a seat is counted before a new plan.
- `supervision_verbs.rs`, over a real lock directory with two projects: the project behind in the order is held and its
  marker is on disk; the marker survives admission; the other project's waiting worker does not take the seat meanwhile.
  `slots` shows the mode and the level (extend the existing `slots` test).

## Verify

```bash
cargo test -p fgos-supervision
cargo test -p fgos --test supervision_verbs slots
cargo test -p fgos --test supervision_verbs seat
fgos coding authority check --diff <branch point>
fgos coding test run --base <branch point>
```

Tests that skip under confinement run in the lead's closing gate; say in the return note which ones skipped.
Name the new host tests with `seat` so the filter finds them. Pass: all green.

## Rollback

Revert the phase commit: heads are then bounded by `maxLeads` alone again, and worker seats keep following the level.
