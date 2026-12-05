# Phase 5: Admission by ceiling and the one order; cutover items

Hold (written as a hold, not a park: a parked phase blocks admission, backlog p-qo6dsjzbfu): do not start until `261125-2137-domain-agnostic-item-component` is `done`. Needs set A's item record (`ceiling`, goals, plan reference on an item) and phase 4.

Status: parked. Capability: code:implement. Decisions: D14, D17, D20, D21; criteria 1, 6, 10.

## Inputs
- Phases 3 and 4 on main. Set A on main: `fgos-work-item` view, `fgos backlog add` input shape with `ceiling`, and whether an item records the plan that answers it (the backlog row's plan reference).
- `packages/supervision/rust/src/portfolio.rs` `order()` (l.372) and `origin_month`; `wake.rs` `admit_ready` (P0 next-freed-slot rule, supervision spec history 2026-11-30).
- `core/config-standard/supervisor.yaml` l.7-8 (`originFloor`), `core/config-schema/supervisor.schema.yaml` l.12.

## Footprint
`packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/src/wake.rs`, `packages/supervision/rust/tests/wake.rs`, `packages/supervision/rust/tests/portfolio.rs`, `core/config-standard/supervisor.yaml`, `core/config-schema/supervisor.schema.yaml`, `plans/261205-2218-work-pull-one-order-for-preparation-and-admission/reports/cutover-*`, `changelog.d/261205-2218-admission-by-item-ceiling-and-pull-order.md`.

## Steps
1. Plan → item (D17): resolve through `source`, either a backlog id directly or a discussion whose `source` names ids; if that fails, take the item whose record names the plan. When a plan reaches several items, the earliest in pull order wins. Write this as one function in `portfolio.rs`.
2. Admission (D14): hold `held-no-ceiling` when no item resolves or the item has no ceiling, and `held-ceiling:<stage>` when the ceiling is below Execute.
3. Order (D20): replace `order()` with phase 4's `pull_order` at stage Execute, so each plan reads its item's keys. A P0 or flow-blocker plan with no room takes the next freed slot and no running lead is stopped (D21). Delete `order()`, `origin_month`, `ports.admission.origin_floor()` and the `originFloor` config key and its schema entry. The goal list now exists, and D20 retires the floor at that point.
4. Cutover (criterion 10), before switching:
   1. Write `reports/cutover-admittable-before.txt`: the dirs today's rule admits (status, blockers, host, verdict), computed on main.
   2. Write `reports/cutover-items.json`: one item per plan in `draft`, `ready` or `running` that resolves to none, with ceiling Execute, a title from the plan, and the plan reference.
   3. Ask the lead to run the host step `fgos backlog add --input .../reports/cutover-items.json`.
   4. Write `reports/cutover-admittable-after.txt` with the new rule. It must equal the before list; if it differs, do not land, and fix the resolution or the minted items.
5. Changelog fragment: admission now reads the item's ceiling, the order is the pull order, and `originFloor` is retired.
6. Tests in `tests/wake.rs`: no ceiling → never admitted; ceiling Plan → never admitted; ceiling Execute → admitted; a flow-blocker plan ahead of a goal-ordered P1; a P0 waiting for a slot takes the next one freed and no lead is stopped. The owning test for the old `order()` in `tests/portfolio.rs` is retired, and the commit names `pull_order`'s tests as the new owner.

## Verify
`cargo test -p fgos-supervision` passes, and `diff reports/cutover-admittable-before.txt reports/cutover-admittable-after.txt` is empty.

## Rollback
`git revert` the phase commit. Then close each item listed in `reports/cutover-items.json` through `fgos backlog`.
