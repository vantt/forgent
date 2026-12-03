# Phase 2: The gate's limits measure what they say

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-sksopwqyto`, `p-3jtwwzchjl`, `p-ldgg5up76w` (one
phase: all change how `supervise.rs` measures a run; the last two are one cause seen on two executors).

## Inputs

- `plan.md` Outcome 2, criterion 2; both rows (Done when).
- Hard ceiling: `controller/launch.rs:416,488,490` (`softAt` null when `timeout_ms` is 0; `hardCeiling` always adds
  `lane_wait_ms`); `supervise.rs:435-440` (`give_back` changes only `soft_at`) and `604-609` (arming);
  `lanes.rs:139-150` (`unused_wait`); `gate.rs:192-197` reads the sealed `hardCeiling`. Contract
  `packages/run-supervisor/contracts/controller/launch.v1.json`.
- Output limit: `supervise.rs:446-457` sums capture file sizes, checked at 995-996; the adapter-judged
  `CaptureTail` at 461; `gate.rs:336` names the stop. Default limit 10,485,760 bytes
  (`packages/execution/engine/src/assignment_runner/seat.rs:469-475`).
- Evidence of the cause: the run record under `.fgos/assignments/unit-run-1795626405322-6e734fef/`
  (`producer/1-fb2/runs/01/gate-exit.json` `stoppedBy: output-limit`; `stdout.log` 10,486,557 bytes, 21,869
  `thinking_delta` lines, 5.66 MB). Ignored by git; read it, never copy it.
- Second sighting (p-ldgg5up76w): `.fgos/assignments/unit-run-1796245732838-cfe6b1f6/producer/1/runs/01/stdout.log`,
  deepseek behind pi, 26,639 `thinking_delta` lines filled the 10 MiB cap in about 12 minutes with no edits. Same
  pi stream, so one fix closes both rows. Ignored by git; read it, never copy it.
- pi's event shape: `docs/history/pi-executor-runtime-capacity/evidence/round4-d4-attempt-gpt55-stdout.jsonl`.
- Tests: `tests/lanes.rs`, `tests/controller_launch.rs`, `tests/gate_ceiling.rs`, `tests/supervise_lifecycle.rs`.

## Files it may write

`packages/run-supervisor/rust/src/controller/launch.rs`, `packages/run-supervisor/rust/src/supervise.rs`,
`packages/run-supervisor/rust/src/lanes.rs`, `packages/run-supervisor/rust/src/gate.rs`,
`packages/run-supervisor/contracts/controller/launch.v1.json`, `packages/run-supervisor/rust/tests/lanes.rs`,
`packages/run-supervisor/rust/tests/controller_launch.rs`, `packages/run-supervisor/rust/tests/gate_ceiling.rs`,
`packages/run-supervisor/rust/tests/supervise_lifecycle.rs`, `packages/run-supervisor/rust/tests/fixtures/**`, and
its report.

## Steps

1. Hard ceiling: when the lane hands back unused wait, the hard ceiling drops by the same amount as the soft one (or
   is sealed from the wait actually spent). One test: a run that waited less than its budget gets a ceiling that adds
   only the wait spent; one that waited the full budget is unchanged.
2. Output limit: confirm the cause from both run records above and write it in the report. Measure the run's real
   output (the capture tail the adapter already judges, or the capture bytes less pi's streamed delta lines), never
   the raw sum of stream events. Keep the byte limit and its default.
3. Write a small pi stream fixture under `tests/fixtures/` shaped like the round-4 evidence (synthetic text, no run
   content). One test: many `thinking_delta` lines with real output under the limit are not stopped; real output over
   the limit is stopped `output-limit`.
4. Do not edit `packages/agent-protocol` (tier-3 phase 6 holds it). If the measure needs the pi adapter, stop and
   ask the lead to widen after tier-3 phase 6 lands.

## Verify

`cargo test -p fgos-run-supervisor`. Pass condition: criterion 2.

## Rollback

Revert the phase's merge commit.
