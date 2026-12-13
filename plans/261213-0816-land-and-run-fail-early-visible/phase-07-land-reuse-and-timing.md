# Phase 7: Land: step timing, progress, per-gate reuse, retry budget

Status: ready. Capability: code:implement. Criteria: 2 (land writer), 9, 10, 11, 12.

## Inputs
- `plan.md` "Decisions taken in planning": Per-gate reuse keeps the regeneration rule whole; Retry budget; the
  progress shape.
- Plan `261207-1357-branch-land-gates-outside-merge-slot` (optimistic order, `slotHeldMs`) and its tests.
- `packages/supervision/rust/src/land.rs`: `LandOutcome` and `TailStep` (~:292-360), `SlotClock` and `step`
  (~:1240-1300), `Gated`/`GatesPassed` (~:1497-1551), `run_gates` (~:2102), `land_branch` retry loop (~:2230-2280),
  `branch_attempt` (~:2427), `plan_outside_slot` (~:2604), `drive` (~:2791), `reusable` (~:3151-3186), `land_paths`
  (~:3831).
- `packages/supervision/rust/tests/land.rs`: `moved_tip_outside_gates_lands_without_regating`,
  `moved_tip_in_gated_path_regates_on_new_tip`, `fourth_attempt_gates_under_the_slot_and_lands`,
  `reused_gates_keep_regenerated_files`, `the_remote_moving_every_time_ends_retries_exhausted_with_no_local_land`, the
  tail-steps test (~:4645).
- `apps/fgos/src/wiring/supervision.rs`: `run_land` (~:4358), the outcome JSON (`tailSteps` ~:4505),
  `record_land_attempt` (~:4563); `fgos_run_supervisor::ticket_progress` from phase 2.
- `.fgos/config.yaml` `land.gates` (~:323-370) and `land.regenerate` (~:374).

## Footprint
- `packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land.rs`,
  `apps/fgos/src/wiring/supervision.rs`, `.fgos/config.yaml` (only `land.gates[*].when`)

## Steps
1. Impact: `reusable`, `run_gates`, `land_branch`, `drive`, `plan_outside_slot`, `LandOutcome` (GitNexus when full;
   `rg` cross-check in `packages/` and `apps/`).
2. Audit the `when` of each `land.gates` command: for the `run-tests` gate (its fixed files plus `{tests}`) and the
   `cargo test {crates}` gate, find reads of repository paths outside their `when` (`rg` the fixed test files and the
   crates for `docs/`, `plans/`, `.fgos/`, `core/`, `domains/` reads). Widen a gate's `when` in `.fgos/config.yaml`
   for every such read found, with an `# @fgos:why` line; record the audit in the commit body.
3. Per-gate reuse: `GatesPassed` keeps which gates passed (by their config index); `reusable` returns the passed set
   minus every gate whose `when` matches a moved path, unless the move matches the regeneration's `when` or a
   regenerated file (then none, as today). `run_gates` skips a gate already in the reused set and records it as reused
   in the outcome (`gatesReused`). The slotted re-read (`drive`) and the slot-first attempt after `MAX_RETRIES` both use
   the same per-gate set, so under the slot only invalidated gates run.
4. Retry budget: a constant `RETRY_BUDGET` of 15 minutes from the first attempt, read through the land's injected clock;
   at each retry decision in `land_branch` past the budget, refuse `land-retries-exhausted` with the attempt count and
   each attempt's milliseconds in the detail.
5. Outside-slot timing: time each step outside the slot with the existing `SlotClock::step` pattern (`sync`,
   `target-wait` (a no-op until phase 8), `candidate`, `door-files`, `regenerate`, `gate:<command>`, `slot-wait`) into
   `outside_steps: Vec<TailStep>` on the outcome; a refusal carries the steps reached so far (on `LandRefusal`, the
   smallest change that reaches the wiring). The wiring writes `outsideSteps` into the land JSON (delivered and refused)
   and one measure per step into the `fgos.land.attempt` record.
6. Progress port: `LandPorts` gains an optional progress callback `Fn(phase, gate, attempt)`; the land calls it at each
   step and at `slot-wait`, `slot-held`, `pushing`, `tail`. The wiring passes a closure that calls
   `ticket_progress::record` (a no-op outside a ticket).
7. Tests in `packages/supervision/rust/tests/land.rs`, extending the owning tests (no new test where one owns it):
   - extend `moved_tip_outside_gates_lands_without_regating` and `moved_tip_in_gated_path_regates_on_new_tip`: a fixture
     with a cheap `plans/*` gate and an expensive code gate (each counts its runs in a file); a move of only `plans/`
     reruns the cheap gate and not the expensive one; a code move reruns both.
   - extend `fourth_attempt_gates_under_the_slot_and_lands`: when the moves touched no gate path, no gate runs under the
     slot.
   - `a_land_that_keeps_losing_races_stops_after_its_retry_budget_naming_each_attempt` (injected clock).
   - extend the tail-steps test: `outside_steps` is in run order, sums to at most the land's duration, and a refused
     land's answer carries the steps it reached.
   - wiring: extend the `record_land_attempt` test in `supervision.rs` (~:6064) to see one measure per outside step;
     add one assertion that the progress closure writes `phase` under a set `FGOS_HEAD_TICKET_PROGRESS`.

## Carried over from the phase 2 review (`reports/lead-261213-2052-wave-1-reviews.md`)
- The Rust confined `request result` client prints the server's `status` string unchanged (no `fgos: ` prefix), so its line
  equals the Node client's; its fallback elapsed time counts from the ticket's `startedAt` in the reply, not from the
  client call. Extend `a_confined_request_result...` in `supervision.rs`.
- Confirm `FGOS_HEAD_TICKET_PROGRESS` is not passed on to worker processes the land or a unit run spawns (a nested
  `fgos` verb must not write the parent ticket's progress); remove it from the child environment if it is.

## Verify
`cargo test -p fgos-supervision --test land` passes (the crate's own land tests, not the workspace);
`cargo test -p fgos --bin fgos wiring::supervision::tests` passes; `cargo clippy -p fgos-supervision -p fgos -- -D warnings`
is clean; `fgos config check` accepts the edited `.fgos/config.yaml`.

## Rollback
`git revert` the phase commit: reuse returns to all-or-nothing and the outcome loses `outsideSteps`.
