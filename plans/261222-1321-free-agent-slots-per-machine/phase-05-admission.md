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

The word *measured* below means the machine has a level in force (`PoolView.level` is set). In *fixed* mode every answer of
admission and of the keeper stays what it is today (criterion 5); the rules below then change nothing.

1. **Admission.** `Capacity` gains the head seats free for this project (`free_for(project, true, ..)`) and the set of lead
   roles that are *due but unseated*. `ready_plan_hold` holds `held-no-lane` when the free head seats minus the size of
   one set of roles is 0. The set starts as the due-but-unseated roles and each plan admitted in this wake adds its lead,
   so no lead is ever counted twice: two free seats admit two ready plans. The fast-lane door uses the same function.
   *Due but unseated* is: a plan running on this machine, whose lead has no live head and whose keeper record the keeper
   would start in this run. A lead that sleeps until a later instant, waits for an answer or a block, or whose phases are all
   parked is not due and holds nothing back.
2. **Markers.** After admission and the keeper pass the host sets this project's head markers.
   - *Who is held*: the plans admission held for a seat or a floor, and the lead and planner starts the keeper held for a
     seat, a floor or a used-up start budget. An unchanged hold is dropped from the keeper's decisions, so read
     the holds themselves (`Caps.held`) and let admission return its holds; never derive the set from the decision list. A plan
     held by `maxLeads` or a block leaves no marker.
   - *What is written*: the marker id is `waiter_id(project_of(main root), role)`. For a role held for a seat ask `ask_seat`: it writes `level` or
     `order` and keeps the first `since`. When it answers yes (the seat is reserved for another lead of this project) write
     `order`. A floor hold writes `floor`. The measure job raises the level on a fresh `level` marker only, so a wrong value
     breaks amendment 2b. The keeper's own markers carry the attempt id `keeper` and are fresh for three keeper intervals,
     at least `HEAD_FRESH_MS`.
   - *What is deleted*: this project's other head markers that carry the attempt id `keeper` or have expired, and at once the
     marker of a role whose start failed in this run for a reason other than `lane-pool-full`. A fresh marker a head's own
     launch wrote stays, so a lead started by hand keeps its turn. A start that succeeded leaves none: the seat taker removed
     it, and it is not written again. Nothing is deleted unless admission judged every ready plan and the keeper pass
     ended without an error.
   - *The lock*: `ask_seat` takes the machine's seat door itself, so never call it while holding the door. The other
     writes and the deletes happen under one short hold of `lanes::door`. Nothing else runs under it, above all no
     admission and no start. When the door is busy this run leaves the markers as they are.
3. **A run that wakes nobody.** `keep.rs` gets one port that says whether the project has a head marker, fresh or expired, and
   one entry of the wake door that runs admission and the keeper but never `decide`, so it cannot start or replace a
   supervisor. `keep::run` calls that entry when no event woke anyone and there is a marker, also when the run
   just stopped a stuck supervisor. A publication refused there is reported as telemetry and tried again on the next run.
4. **The keeper.** `start_hold` asks the pool by kind: a lead or planner a head seat, a capability a worker seat, any
   other head none. A running plan's own lead is asked too, while its `maxLeads` slot stays unjudged as today. `start_hold`
   also serves read-only callers, so it reads the view (`free_for`) and never calls `ask_seat`.
   The start budget is two numbers, head seats and worker seats; a start that takes no seat is not counted, so a full
   pool never blocks a shaper or the supervisor.
   A head start refused `lane-pool-full` (the host answers the code followed by `: <why>`) does not end the pass: record a hold
   after the start already recorded and go on with the next decision. A start followed by that hold costs no round. Two places
   count rounds today, `keeper.rs` and the standing-order planner's cap in `supervision.rs`; both use one function for
   it. A capability start is detached and waits for its seat itself, so its refusal never comes back; only the question
   before the start covers it, as today.
5. `fgos slots` keeps its fields and adds the mode, the level, when it last changed and was last measured, the thresholds in use, heads and
   workers held, seats by project and the waiting projects, under one new key: `heads` already means something else there.
   No file holds the thresholds in use, so compute them with the same function `presence measure` uses.
6. Reword `supervisor.maxLeads` (the project's own cap over the machine's level). Then the docs: supervision spec
   (admission, the level, decision history with the owner amendments; a planner that waits for approval leaves the
   planner cap but keeps its session and so its seat), the `fgos slots` reference and manifest text, and
   the changelog fragment.

## Tests

- `keeper.rs`: with a head marker and no open event, a keeper run admits the held plan once a seat is free; the same
  after the marker expired, and after a floor hold cleared. With an open `review-due` event it starts no supervisor. A `lane-pool-full` start leaves a hold, costs no round, and the next decision still runs. A start
  refused `lease-refused` and a withdrawn plan each lose their marker.
- `keeper.rs`/`sources.rs`: a full pool holds a lead start and a worker start and lets a shaper start.
- `wake.rs`: with two free head seats two ready plans are admitted and a third is held; a due lead without a seat is counted
  before a new plan; a lead that sleeps, waits for an answer or is all parked is not; in fixed mode a running plan without a
  lead changes nothing.
- The markers: a second keeper run with an unchanged hold keeps the marker and its first `since`; a pass that broke off
  deletes none; a lead started by hand and refused keeps its fresh marker; a seated lead has none; a busy door leaves all as
  they are; with a keeper interval of 300 seconds the marker is fresh for 900.
- Both round counters skip a start that ended `lane-pool-full`.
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
