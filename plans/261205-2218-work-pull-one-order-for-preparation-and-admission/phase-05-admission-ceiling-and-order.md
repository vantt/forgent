# Phase 5: Admission by ceiling and the one order; cutover items

Status: ready (re-plan 2026-12-17). Capability: code:implement. Decisions: D14, D17, D20, D21; criteria 1, 6, 10.

## Inputs
- Phases 3 and 4. `portfolio.rs` `order()` and `origin_month`; `wake.rs` `admit_ready` and `Admission::origin_floor`;
  the wiring's `origin_floor`, `HostAdmission`, `HostPortfolio::read_with_refusals` (it orders the read too).
- `core/config-standard/supervisor.yaml` and `core/config-schema/supervisor.schema.yaml` (`originFloor`).

## Footprint
`packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/src/wake.rs`,
`packages/supervision/rust/tests/wake.rs`, `packages/supervision/rust/tests/portfolio.rs`,
`apps/fgos/src/wiring/supervision.rs`, `core/config-standard/supervisor.yaml`,
`core/config-schema/supervisor.schema.yaml`, `plans/.../reports/cutover-*`,
`changelog.d/261205-2218-admission-by-item-ceiling-and-pull-order.md`.

## Steps
1. Plan -> item (D17), one function in `portfolio.rs`: a `source` entry that is an item id, else the item ids of a
   discussion the plan names (its `source`, read by the wiring), else the item whose `source` names the plan; several:
   the earliest in pull order.
2. `Admission::work()` replaces `origin_floor()`: the item view, the discussion sources and `now`, read by the wiring
   through the work-item record. A plan whose item cannot be resolved or has no ceiling holds `held-no-ceiling`; a
   ceiling below `execute` holds `held-ceiling:<stage>`. `lane: fast` plans are exempt (owner-invoked door).
3. Order (D20): ready plans in the order of their items in `pull_order` at stage `execute`; delete `order()`,
   `origin_month`, `origin_floor` (port, wiring, config key, schema entry). The plans read is no longer ordered.
4. Cutover: `reports/cutover-admittable-before.txt` (today's rule, live), `reports/cutover-items.json` (items to mint
   and items to set ceiling `execute`), the host steps for the landing session, and the after file once they ran.
5. Changelog fragment; tests in `tests/wake.rs` (no ceiling, ceiling plan, ceiling execute, a flow-blocker plan ahead
   of an older one, a P0 waiting takes the next freed slot and no lead is stopped). The old `order()` tests in
   `tests/portfolio.rs` retire; `tests/pull_order.rs` owns the order.

## Verify
`cargo test -p fgos-supervision` and `cargo test -p fgos supervision` pass.

## Rollback
`git revert` the phase commit; close the minted items and unset nothing (a ceiling `execute` is today's behaviour).
