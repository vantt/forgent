# Phase 01 result: admission

Status: DONE

## What changed

- Parked compare (`apps/fgos/src/wiring/supervision.rs`, `portfolio.rs`): the admission publish compared a bare `read_plan` with a plan that already had parked phases attached. It now compares against `portfolio::without_parked(plan)`, so both sides are bare and only a real `plan.md` change refuses `admission-plan-stale`.
- Origin-month floor: new config key `supervisor.originFloor` (default `"2611"`) in `core/config-standard/supervisor.yaml` and `core/config-schema/supervisor.schema.yaml`. `portfolio::order(plans, origin_floor)` ranks by priority; at one priority, plans at or after the floor come first; then `created` and directory name as before. A plan's month is its directory `yymm` prefix, or the `yymm` of `created` when the directory has none. The wiring reads the key (`origin_floor`) for both the plans view and the wake door, through a new `Admission::origin_floor` method with a `None` default. A malformed or missing value refuses with `config-invalid:supervisor.originFloor`; the wake then leaves judgement set.
- Refusal record: a failed publication's span error is now `publish-failed:<code> item=plans/<dir>/plan.md source=[<ids>] rule=<code>`. The code prefix is unchanged.

## Tests

- `packages/supervision/rust/tests/portfolio.rs`: `at_one_priority_plans_from_the_origin_month_floor_on_come_first` (new); the existing order test now passes `None`.
- `packages/supervision/rust/tests/wake.rs`: `a_failed_publication_never_starts_a_lead` asserts the item and rule.
- `apps/fgos/tests/supervision_verbs.rs`: `a_ready_plan_with_a_parked_phase_is_admitted_and_only_a_real_plan_edit_refuses_it_as_stale` (new, parked half). The edit-between-read-and-publish half keeps its existing owner, `a_clone_with_a_stale_trunk_refuses_the_plan_the_winner_already_claimed`, which still passes.
- `cargo test -p fgos-supervision`: all green. `cargo test -p fgos --test supervision_verbs`: 36 passed.

## Left open

- I did not run the parked test against the old compare, so I have not seen it fail before the fix.
- The door's own refusal detail (for example which item `write-item-invalid` named) is dropped in `session_write_publish.rs`, which is outside this phase's scope. The record carries the item, the plan's source ids and the code as the rule. Carrying the door's detail needs a follow-up there.
- Phase 7 also writes `portfolio.rs`; the `order` signature changed here, so it rebases onto this.
- The spec and skill text that mention `publish-failed:<code>` were not touched (out of scope).
