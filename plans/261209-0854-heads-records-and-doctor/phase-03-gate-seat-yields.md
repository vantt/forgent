# Phase 3: A release run yields the gate seat to a waiting lead check

Parked: land door refuses the branch (prepare: wal-record-too-large, ticket c-1639-1796808733531); branch heads-records-and-doctor/p03 tip a6f2a429af is reviewed and ready; lifts: plans/261209-0854-land-and-disk-reliability

Row: p-lyyymkebsf (the remainder of p-oltzcvhioi). Criterion 6 (debt-ok). Wave 2: shares `head_request.rs` with other active plans.
Capability: `code:implement`.

## Inputs

- `plans/261208-1153-land-gate-blockers-group1/reports/closing.md` (row table: "a release run yielding to a waiting
  lead check is not built (debt-ok, criterion 13): needs a waiting marker and a per-caller rule in the shared seat
  code") and commit `0b27413b57` (what was built: the holder file and the holder in the refusal).
- `packages/run-supervisor/rust/src/head_request.rs`: `GateSeat`, `gate_holder_file`, `write_gate_holder`,
  `read_gate_holders`, `gate_busy_message`, `HostRelease::take_gate` (about lines 2600 to 2790) and its two callers
  (release run, about line 4212; release check, about line 4588). `packages/run-supervisor/rust/src/lanes.rs`
  (`take`, `GATE_POOL`).
- Plan `261208-1033-full-gate-green-under-load` (`done`, closed at `2c9a355890`), phase 4
  (`phase-04-gate-env-and-seat.md`), landed in the same file at `919ae53e2f`: read those commits first. Its step 3 decided a queue is not added;
  this phase adds one marker and one rule only, which is below a queue (RUL104). If main already orders callers at the seat,
  stop and record "already built" in the report.
- `docs/platform/run-supervisor/spec.md` (gate pool section).
- Events 0753f9a9125d6d80 and ed95a311ddce83b7 (a release run held the seat 30 minutes while a lead check waited and
  failed `gate-lane-busy`).

## Footprint

`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`docs/platform/run-supervisor/spec.md`, `changelog.d/261209-0854-heads-records-doctor-gate-seat.md`.

## Steps

1. Write down the rule in the spec first, in the gate pool section: a release check that finds the pool full writes a
   waiting marker beside the holder file (`<gate pool>/<ticket>.waiting.json`, with `role`, `ticket`, `since`, the
   same shape and writer as the holder file) and removes it when it takes a seat or gives up; a release run, before
   it tries for a seat, looks for a fresh waiting marker and, while one exists, waits instead of taking a freed seat.
   A marker is fresh when its `since` is within the gate wait (`release.gate.waitSec`), so a marker left by a
   crashed waiter stops mattering without any new liveness code. A rollback takes no seat and ignores the rule. A
   release check never yields to another check. The run's own wait stays `release.gate.waitSec` and ends in the
   existing `gate-lane-busy`, whose message names the waiting check.
2. Implement it inside the existing seat code, no new module: give `take_gate` the caller kind it already knows at
   its two call sites (an enum with two cases, or a bool, whichever keeps the signature smallest); the check path
   writes the marker through the same helper as the holder file (generalise `write_gate_holder` to take a file name
   rather than copying it) and removes it in the `GateSeat` drop or a small guard next to it; the run path polls
   `read_waiting` (one more function beside `read_gate_holders`) between its non-blocking `lanes::take(.., 0)`
   attempts. Search first (`rg 'holder.json|waiting' packages/run-supervisor`) and reuse any polling helper that
   exists before writing one.
3. Do not touch the environment scrub, the checkout materialisation or the holder text that plan landed;
   if the file moved under you, rebase and re-apply only the seat functions.
4. Changelog fragment `changelog.d/261209-0854-heads-records-doctor-gate-seat.md`: one `- Changed:` bullet: a release
   run waits behind a lead release check queued for the gate seat.

## Owning proof (design principle 8)

`packages/run-supervisor/rust/tests/head_request.rs`, test "a release run waits while a fresh lead check waiting
marker exists, takes the seat once it is gone, ignores a marker older than the gate wait, and a check or rollback
ignores the rule". Why no existing test proves it: the existing gate tests prove the holder naming and the pool
ceiling, not the order between two callers. Use the file's existing gate-seat fixtures (the ones added with the
holder naming) and a short `release.gate.waitSec`. No e2e test is added.

## Verify

`cargo test -p fgos-run-supervisor --test head_request` exits 0. Pass: the new test fails on the old code.
Live check, after the phase lands in an activated release (a `release run` is the supervisor's verb): with two heads available, one `fgos release check --worktree` waiting while a `release run` arrives
shows the check taking the seat first (read the two tickets with `fgos request result <ticket>`); record the result in
the closing report (phase 6), or name why it was not run.

## Rollback

`git revert` the phase commit; the holder file and its message stay as landed.
