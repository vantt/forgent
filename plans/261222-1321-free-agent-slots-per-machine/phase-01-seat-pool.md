# Phase 1: One seat pool for every project

Leads, planners and workers take a seat of one machine pool; projects share it by a fixed order. Criteria 1, 3, 4, 5 and
the "stops nobody" half of 2. Decisions D3, D4, D6.

## Inputs

- `plan.md` of this directory: "Owner amendments" and "Design choices" 2 to 8.
- `packages/run-supervisor/rust/src/lanes.rs`, `supervise.rs` (`take_for` call), `adopt.rs` (`lanes::adopt` call),
  `controller/launch.rs` (`build_envelope`, `read_launch_settings`, `lane_transport`, the wait budgets), `gate.rs`
  (reads `lanes.waitMs`).
- `packages/execution/engine/src/assignment_runner/seat.rs` (`prepare_attempt_seat`),
  `packages/execution/engine/src/transport_round/session_attempt.rs` (`launch_session_attempt`).
- `docs/platform/run-supervisor/spec.md` section 5.4, `docs/platform/holder-lock/spec.md`.
- Phase 2's `packages/run-supervisor/rust/src/machine_capacity.rs`: the level, the pool names, the count of held seats.

## Files this phase may write

`packages/run-supervisor/rust/src/{lanes,supervise,adopt}.rs`,
`packages/run-supervisor/rust/src/controller/launch.rs`,
`packages/run-supervisor/rust/tests/{lanes,controller_launch,adopt_matrix}.rs`,
`packages/run-supervisor/contracts/envelope.v3.json`, `packages/run-supervisor/contracts/controller/launch.v1.json`,
`packages/execution/engine/src/assignment_runner/seat.rs`,
`packages/execution/engine/src/transport_round/session_attempt.rs`,
`packages/execution/engine/src/assignment_runner/execute.rs`,
`packages/execution/engine/tests/{assignment_runner,transport_round}.rs`,
`packages/execution/contracts/execution-routes/execution-routes.v1.json`, `packages/execution/contracts/assignment-runner/lanes.v1.json`,
`apps/fgos/src/wiring/unit_run_host/session_attempt.rs`, `apps/fgos/src/wiring/unit_run_host/tests/terminal.rs`,
`packages/holder-lock/contracts/lock-registry.v1.json`, `docs/platform/holder-lock/spec.md`,
`apps/fgos/src/wiring/head_session/{start,rotate,vectors}.rs`,
`packages/session-host/contracts/head-session-refusals.v1.json`, `docs/platform/run-supervisor/spec.md`.

## Steps

1. Heads take seats in their own pool `<lockRoot>/head-seat/<k>.lock` (the pool names are phase 2's, in `machine_capacity.rs`), workers stay in `lane/`. A seat has a sidecar
   `<k>.holder.json` (`{project, attemptId, since}`); the kind comes from the directory, and a sidecar counts only while
   its lock is held. A waiter has a marker `<lockRoot>/seat-waiting/<id>.waiting.json` (`{project, kind, role, attemptId, since, freshUntil, refusedBy}`, `refusedBy` one of `level`, `order` or `floor`).
   The id is a file-safe digest over project and head role (a worker: project and attempt id), made by one public
   function of `lanes.rs`, so the keeper and the launched supervisor name the same marker, two projects with a head of the
   same name never share one, and no `:` reaches a file name. A worker's marker is fresh for 10 seconds from its last try;
   a head's for 3 minutes when the supervisor writes it, and the keeper then refreshes it by its own interval (phase 5).
   A marker that exists keeps its first `since`. Others ignore a
   marker that is past `freshUntil` or refused by a floor; only its own project or its own taker deletes it.
2. Write the decision as one pure function over (limit, held seats, fresh waiters, asker), by design choices 3 to 6. Put
   counting, deciding, locking the seat, writing its sidecar and removing the asker's own marker under one machine lock
   `<lockRoot>/lane-door.lock` (outside `lane/`, whose registry row matches any file name there), held only for that.
   Add the rows `lane-door` (rank 75: taken before a seat, whose rank is 80) and `head-seat` (rank 80) to the lock registry.
   The door has its own bounded wait of 5 seconds, a constant apart from the seat's `waitMs` (0 for a head). A worker
   that misses the door has made one failed try and goes on waiting; a head is refused `lane-pool-full` with the reason
   that the door was busy.
   A read-only probe (`snapshot`, phase 2's `seats_held`) can hold a free seat's lock for an instant without the door. So
   when the count leaves room but no seat locks, sweep again, at most 5 times 25 ms apart, before refusing.
3. A waiting taker refreshes its marker, retries about once a second (not every 25 ms) and reads the level again on
   every try. `lanes::take` keeps serving `GATE_POOL` unchanged.
4. Extend the envelope's `lanes` with optional `project`, `kind` and `replaces`. `lane_transport` writes them; a session
   carries `lanes` only for the personas `lead` and `planner` (one constant in `lanes.rs`), with `waitMs` 0;
   `config_of` no longer refuses a session. The project is the Identity project id, or the main checkout path when there
   is none. `replaces` is an argument of `place_head`, set only by `HostRotate::place` (not a `StartArgs` field, whose
   other builders live outside this phase), then travels in the start request, `SessionLaunch` and `SeatInput`; a relayed
   `session start` cannot set it. Update their other builders and the `launch-session` payload in
   `execution-routes.v1.json`.
5. A `replaces` seat and an adopted live agent always take the next free `k`, above the level when needed; adopt keeps
   recording `lane-pool-over` in that case. An adopted agent's seat is held as long as the adopt call holds it today;
   this phase does not lengthen that.
6. A head refused for lack of a seat ends with the code `lane-pool-full` all the way to the caller of
   `fgos session start` (`role_refusal` in `head_session/start.rs` passes only two codes today), with a vector in
   `head-session-refusals.v1.json`, and its account lease is given back. Three points make that true:
   - **Before the pane.** `launch_session_attempt` asks the pool before `prepare_seat` allocates a pane: a door function of
     `lanes.rs` decides like a take, writes or refreshes the marker when it refuses, and holds nothing. The session
     driver port carries the question; a session without `lanes` and one with `replaces` skip it. A refusal here is
     before the handover, so the existing rule gives the lease back and no pane is left behind. Do not touch
     `terminal_slot.rs`.
   - **After the handover.** The seat can still go to another taker in between. When the bind ends `exited` and the
     attempt's `start-refused.json` names `lane-pool-full`, the error carries that code and the controller releases the
     lease after `adopt` (`handed_over` alone blocks it today). Every other exit keeps today's rule. The pane kept in
     this rare case has the usual retain window.
   - **A waking head.** In `place_head` the check for `lane-pool-full` comes before the resume fall-back: a full pool is
     not a failed resume. It starts no second session, writes no `resumeRefused`, and leaves the slept placement record and
     the kept transcript as they were, so the next start resumes.
7. Keep `lanes::snapshot(lock_root, ceiling)` compiling for its three callers in `apps/fgos/src/wiring/supervision.rs`
   (phase 5 moves them) and add the view phases 4 and 5 need: level or fixed, held by kind and project, waiters, and
   "free for this project and kind". Update spec section 5.4, the contracts and the holder-lock spec.

## Tests

In `tests/lanes.rs`, unless named otherwise; extend existing tests where one covers the behaviour.

- Two projects over one lock directory and many threads never hold more than L, and one last seat goes to exactly one.
- The order: fewest agents first; on a tie the longer wait; an expired marker and one refused by a floor count
  for nothing and stay on disk; a head waiter blocked
  by the half rule does not keep a worker out.
- With every seat held by heads of two projects, one worker runs at a time and the two projects take turns by the order.
- A waiter refused by the level and one refused only by the order are marked differently.
- A lower level stops nothing: held seats stay held, new takers wait.
- A free seat whose lock a reader holds for an instant is still taken; a busy door is waited for with `waitMs` 0, and a door
  held longer refuses a head by name.
- A sidecar whose lock nobody holds counts for nothing, whatever it says.
- Two projects with a head of the same role have two markers, and the ids are valid file names on Windows.
- `tests/transport_round.rs`: a full pool found before the seat is prepared prepares none, releases the lease and answers
  `lane-pool-full`; an exited bind refused `lane-pool-full` releases the lease after `adopt`. The existing test of an exit
  for another reason stays as it is.
- `head_session/vectors.rs`: a waking head refused `lane-pool-full` launches once, and the next start still resumes.
- No level, or pressure unreadable for 10 minutes: workers stop at the ceiling, heads are not limited. An old level of a
  stopped job still counts.
- A replacing head and an adopted agent get a seat above the level (`tests/adopt_matrix.rs` for the adopt side); a head
  started with `beside` and no flag does not.
- A held head seat leaves every `lane/<k>.lock` free for a sweep of the old form.

## Verify

```bash
cargo test -p fgos-run-supervisor lanes
cargo test -p fgos-run-supervisor controller_launch
cargo test -p fgos head_session
fgos coding authority check --diff <branch point>
fgos coding test run --base <branch point>
```

Pass: all green, and the gate pool's tests in `tests/lanes.rs` and `tests/head_request.rs` are unchanged.

## Rollback

Revert the phase commit. The files under `<stateRoot>/capacity/` and `<lockRoot>/lane/*.json` are ignored by the old code.
