# Phase 01: The keeper sees a park at once and names a lead as recorded

Rows: p-f7i2dktbjg, p-ab53wmeaho. Capability: `code:implement`.

## Inputs

- `packages/supervision/rust/src/portfolio.rs`: `plan_on_record` (overlays plan status, lead, host only),
  `all_parked`, `head_name`, `ArtifactFacts`, trait `ArtifactRecord`.
- `packages/supervision/rust/src/sources.rs` (no lead need when `all_parked`) and its test
  `a_running_plan_whose_remaining_phases_are_all_parked_yields_no_lead_need` in `tests/sources.rs`.
- `packages/supervision/rust/src/supervisor.rs`: the plans view computes `headName` from `head_name(handle, dir)`;
  `lead_load` already accepts either name.
- `apps/fgos/src/wiring/supervision.rs` `impl ArtifactRecord for DoorRecord` (read only here): the record's
  artifacts by address. Phase statuses are written as `plan:<dir>#phase-<id>`.
- Evidence: plan 261217-2009's park reached trunk at 05:12Z on 2026-12-18, after the keeper restarted its lead at
  04:25Z; `headName` `forgent-261209-0854-land-a-1d8f4` vs lead `head:lead-forgent-261209-0854-land-and` on 2026-12-09.

## Footprint

`packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/src/supervisor.rs`,
`packages/supervision/rust/tests/sources.rs`, `packages/supervision/rust/tests/portfolio.rs`,
`changelog.d/keeper-reads-recorded-parks.md`.

## Steps

1. Confirm the record's artifact map carries `plan:<dir>#phase-<id>` addresses (read `backlog_host::read_artifacts`
   output on a plan with a phase fact). If it does not, ask `fgos supervisor widen` for the adapter in
   `apps/fgos/src/wiring/supervision.rs` and run after phase 04 (same file).
2. Extend `plan_on_record`: each phase whose `plan:<dir>#phase-<id>` fact has a status takes that status; a phase
   with no fact keeps the file's. The record stays the one authority; no second reader.
3. Test in `tests/sources.rs`: a running plan whose file shows phase 1 `done`, phase 2 `draft`, with a record fact
   `parked` for phase 2, yields no lead need.
4. In the plans view, `headName` is the name inside the recorded lead role (`head:lead-<name>` gives `<name>`) when
   `plan.lead` is set, and `head_name(handle, dir)` only when it is not. Test in `tests/portfolio.rs` (or beside the
   plans view if it is not public): both cases.
5. Changelog fragment.

## Verify

`cargo test -p fgos-supervision --test sources --test portfolio` pass;
`fgos coding test run --base 3522026328881c74ff2a172ebac660c2f5d16403` green.

## Rollback

Revert the phase commit; no state outside the repository changes.
