# Phase 02: A wake with every lead slot full records one hold

Row: p-bzx55qofsm. Capability: `code:implement`.

## Inputs

- `packages/supervision/rust/src/wake.rs`: `wake()` runs `close_finished`, `admit_ready`, the keeper; `admit_ready`
  and `ready_plan_hold` write one `fgos.supervisor.wake` span per held plan with outcome `nothing-admissible`
  (error `held-max-leads` or `held-no-lane`); `decide()` and `CAPACITY_KINDS`.
- `packages/supervision/rust/src/supervisor.rs` `lead_slot_free` / `lead_load` (read only).
- `packages/supervision/rust/tests/wake.rs`: `capacity_events_with_nothing_admissible_are_handled_by_the_watcher`
  and the lane-freed admission test.
- Review run unit-run-1796796618270-a08c25a8 (2026-12-09): 1,257 of 1,664 wakes nothing-admissible at leadsLive ==
  maxLeads == 2. Plan 261219-2355-measure-supervisor-wakes-true-false owns the measurement (no change here).

## Footprint

`packages/supervision/rust/src/wake.rs`, `packages/supervision/rust/tests/wake.rs`,
`changelog.d/wake-lead-slots-full.md`.

## Steps

1. In `wake()`, when no lead slot is free, skip `admit_ready` and write one span for the wake with outcome
   `held-max-leads` (no per-plan `nothing-admissible` spans); `close_finished` and the keeper still run, and
   judgement events still wake the supervisor head as today.
2. When a slot is free, behaviour is unchanged (per-plan holds for `held-no-lane` stay).
3. Tests in `tests/wake.rs`: (a) two ready plans, slots full, a `lane-freed` event: no admission, exactly one hold
   span; (b) a running plan closes in `close_finished` (slot frees) with no `lane-freed` event: the same wake or the
   next tick admits the ready plan (the proof point named in plan.md Risks); (c) the existing lane-freed admission
   test still passes.
4. Changelog fragment.

## Verify

`cargo test -p fgos-supervision --test wake` pass; `fgos coding test run --base 3522026328881c74ff2a172ebac660c2f5d16403` green.

## Rollback

Revert the phase commit.
