# Phase 1: One seat pool for every project

Leads, planners and workers take a seat of one machine pool; projects share it by a fixed order. Criteria 1, 3, 4, 5 and
the "stops nobody" half of 2. Decisions D3, D4, D6.

## Inputs

- `plan.md` of this directory: "Design choices" 2 to 7.
- `packages/run-supervisor/rust/src/lanes.rs`, `supervise.rs` (`take_for` call), `adopt.rs` (`lanes::adopt` call),
  `controller/launch.rs` (`build_envelope`, `read_launch_settings`, `lane_transport`, the wait budgets), `gate.rs`
  (reads `lanes.waitMs`).
- `packages/execution/engine/src/assignment_runner/seat.rs` (`prepare_attempt_seat`),
  `packages/execution/engine/src/transport_round/session_attempt.rs` (`launch_session_attempt`).
- `docs/platform/run-supervisor/spec.md` section 5.4, `docs/platform/holder-lock/spec.md`.
- `packages/run-supervisor/rust/src/assignment_layout.rs`: the example of a module outside the `supervise` feature.

## Files this phase may write

`packages/run-supervisor/rust/src/{lanes,machine_capacity,lib,supervise,adopt}.rs`,
`packages/run-supervisor/rust/src/controller/launch.rs`,
`packages/run-supervisor/rust/tests/{lanes,controller_launch,adopt_matrix}.rs`,
`packages/run-supervisor/contracts/envelope.v3.json`, `packages/run-supervisor/contracts/controller/launch.v1.json`,
`packages/execution/engine/src/assignment_runner/seat.rs`,
`packages/execution/engine/src/transport_round/session_attempt.rs`,
`packages/execution/engine/tests/assignment_runner.rs`, `packages/execution/contracts/assignment-runner/lanes.v1.json`,
`apps/fgos/src/wiring/unit_run_host/session_attempt.rs`, `apps/fgos/src/wiring/unit_run_host/tests/terminal.rs`,
`packages/holder-lock/contracts/lock-registry.v1.json`, `docs/platform/holder-lock/spec.md`,
`docs/platform/run-supervisor/spec.md`.

## Steps

1. Add `machine_capacity.rs`, outside the `supervise` feature so the coding pack can link it with
   `default-features = false`. It is the only reader and writer of `<stateRoot>/capacity/`: `level.json`
   (`{level, changedAt, measuredAt}`, epoch seconds), `samples.jsonl` (kept to about two days), `hardware.json`,
   `runs.jsonl` (standard runs: seconds, CPU seconds, mean disk pressure, agents). It also counts the held seats, for the
   same caller. Every function takes the state root as an argument. A level is *measured* only when `measuredAt` is at
   most 600 s old; the old number stays in the file, so a machine that measures again goes on from it. A missing or
   unreadable file is "no level", never level 0.
2. In `lanes.rs`, give a seat a sidecar `<k>.holder.json` (`{project, kind, attemptId, since}`, kind `head` or `worker`)
   and a waiter a marker `<id>.waiting.json` (`{project, kind, since, freshUntil}`). A sidecar counts only while its seat
   lock is held; a held seat without a readable sidecar is a worker of an unknown project. A marker past `freshUntil` is
   ignored and removed.
3. Write the decision as one pure function over (limit, held seats, fresh waiters, asker), by design choices 3 to 5, and
   put counting, deciding, locking the seat and writing its sidecar under one machine lock `<lockRoot>/lane/door.lock`,
   held only for that. The seat index is any free `k`; the count, not the index, bounds the pool. Count with the
   read-only `probe`, not by listing holders. Register `lane-door` in the lock registry with a rank just below `lane`.
4. Let a waiting taker refresh its marker, retry about once a second (not every 25 ms) and read the level again on every
   try, so a wait follows a level that moved. `lanes::take` keeps serving `GATE_POOL` unchanged.
5. Extend the envelope's `lanes` with optional `project`, `kind` and `replaces`. `lane_transport` writes them; a session
   carries `lanes` only for the personas `lead` and `planner` (one constant in `lanes.rs`), with `waitMs` 0;
   `config_of` no longer refuses a session. The project is the Identity project id, or the main checkout path when there
   is none. A rotation successor (`beside` is set) carries `replaces: true`.
6. A `replaces` seat and an adopted live agent always take the next free `k`, above the level when needed; adopt keeps
   recording `lane-pool-over` in that case.
7. A head refused for lack of a seat ends its launch with the code `lane-pool-full` (from `start-refused.json`), not
   `launch-unknown`, and its account lease is given back.
8. Keep `lanes::snapshot(lock_root, ceiling)` compiling for its three callers in `apps/fgos/src/wiring/supervision.rs`
   (phase 4 moves them) and add the view phase 4 needs: level or fixed, held by kind and project, waiters, and "free for
   this project and kind". Update spec section 5.4, the two contracts and the holder-lock spec row.

## Tests

In `tests/lanes.rs`, unless named otherwise; extend existing tests where one covers the behaviour.

- Two projects over one lock directory and many threads never hold more than L, and one last seat goes to exactly one.
- The order: fewest agents first; on a tie the longer wait; an expired marker counts for nothing; a head waiter blocked
  by the half rule does not keep a worker out.
- With every seat held by heads, one worker still gets a seat, and a second one waits.
- A lower level stops nothing: held seats stay held, new takers wait.
- No level, or a level measured more than 600 s ago: workers stop at the ceiling, heads are not limited.
- A replacing head and an adopted agent get a seat above the level (`tests/adopt_matrix.rs` for the adopt side).
- A seat without a sidecar counts as a worker.

## Verify

```bash
cargo test -p fgos-run-supervisor lanes
cargo test -p fgos-run-supervisor controller_launch
fgos coding authority check --diff <branch point>
fgos coding test run --base <branch point>
```

Pass: all green, and the gate pool's tests in `tests/lanes.rs` and `tests/head_request.rs` are unchanged.

## Rollback

Revert the phase commit. The files under `<stateRoot>/capacity/` and `<lockRoot>/lane/*.json` are ignored by the old code.
