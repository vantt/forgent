# Phase 1: Admission sees parked phases, ranks by the standing order, names its refusal

Parked: lane-pool-full, every code:implement unit refused start on 2026-12-04 (event e70b360f6a22eccc); lifts: supervisor

Capability: `code:implement`. Wave 1. Rows: `p-qo6dsjzbfu`, `p-24daj7rjgg`, `p-tr2u3bdlce` (part 1).

## Inputs

- `plan.md` Outcome 1, criterion 1; the three rows (Done when).
- `apps/fgos/src/wiring/supervision.rs` near 935: the stale check compares a bare `read_plan` with the plan that
  `packages/supervision/rust/src/portfolio.rs` near 196 `attach_parked` filled, so a plan with a parked phase always
  looks changed.
- `portfolio.rs` near 356-370 `order` (priority, then `created`, then directory name).
- `plans/standing-orders.md` § "2026-11-30 10:05: finish November first" (origin month from the plan directory prefix;
  `created` for discussions and rows; running items and prerequisites may continue).
- `packages/supervision/rust/src/wake.rs` near 536-543 (`publish-failed:{code}` only).
- Config standard: `core/config-standard/supervisor.yaml`, `core/config-schema/supervisor.schema.yaml`.
- Tests: `apps/fgos/tests/supervision_verbs.rs`, `packages/supervision/rust/tests/{portfolio,wake}.rs`.

## Files it may write

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/src/wake.rs`,
`packages/supervision/rust/tests/portfolio.rs`, `packages/supervision/rust/tests/wake.rs`,
`core/config-standard/supervisor.yaml`, `core/config-schema/supervisor.schema.yaml`, and its report.

## Steps

1. Make the stale compare read both sides the same way (both with parked phases attached, or both bare), so only a
   real change to `plan.md` refuses `admission-plan-stale`. One owning test in `supervision_verbs.rs` covers both
   cases.
2. Add one supervisor key for the origin-month floor (default `2611`, the 10:05 order) and rank at one priority:
   items at or after the floor first, then the existing order. Prove the order in `tests/portfolio.rs`.
3. On a failed admission publication, record the item and the rule with the code where `supervisor plans` and the
   wake span read it; prove it in `tests/wake.rs`.

## Verify

`cargo test -p fgos-supervision`; `cargo test -p fgos --test supervision_verbs`. Pass condition: criterion 1.

## Rollback

Revert the phase's merge commit.
