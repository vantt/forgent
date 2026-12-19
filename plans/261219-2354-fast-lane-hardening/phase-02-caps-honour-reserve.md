# Phase 2: Lead and planner caps honour the fast-lane reserve; spec and changelog

Row: `p-cogpl73u3o` (fault 3). Capability: `code:implement`.

## Inputs

- `plans/261219-2354-fast-lane-hardening/plan.md` (Current state, criteria 5-6).
- `packages/supervision/rust/src/supervisor.rs` (`lead_load`, `fast_lead_load`, `lead_slot_free`).
- `packages/supervision/rust/src/standing_order_source.rs` (`StandingOrders::verdict`, the `AtCap` branch).
- `apps/fgos/src/wiring/supervision.rs` (`KeeperPlayers::start_hold`, `claim_lead_slot`, `claim_planner_slot`,
  `current_lead_load`, and where `StandingOrders.lead_load` is filled).
- `core/config-standard/supervisor.yaml` (`fastLaneLeads`).
- The phase 1 diff on the plan branch.

## Footprint

- `apps/fgos/src/wiring/supervision.rs`
- `packages/supervision/rust/src/supervisor.rs`
- `packages/supervision/rust/src/standing_order_source.rs`
- `packages/supervision/rust/tests/wake.rs`
- `packages/supervision/rust/tests/standing_order_source.rs`
- `docs/platform/supervision/spec.md`
- `changelog.d/261219-2354-fast-lane-door-hardening.md`

## Steps

1. Write the row's literal case first (a running fast plan inside its reserve, a dead lead of a running normal plan,
   `maxLeads` 1): if it already passes since `429fc50de2`, say so in the commit body and keep the case as the keeper's
   proof. Then the failing cases: a planner start and a lead start for a plan not yet `running`, both held `lead-cap`
   or `at-cap` today while only fast plans inside the reserve run.
2. Add one function in `supervisor.rs` for the load `maxLeads` caps: `lead_load` less `min(fast_lead_load,
   fastLaneLeads)`. `lead_slot_free` uses it.
3. Feed that load to the keeper's lead slot and planner slot (`start_hold`) and to `StandingOrders.lead_load`, reading
   `supervisor.fastLaneLeads` with `required_capacity`. Delete the raw comparisons (L10).
4. Update `docs/platform/supervision/spec.md` section Fast lane (phase 1's door order and resume, this phase's cap
   rule) and add a dated line to its decision history; write the `changelog.d` fragment (`- Fixed:`).
5. Run the verify below.

## Verify

- `cargo test -p fgos-supervision` cases in `tests/wake.rs` and `tests/standing_order_source.rs`, the keeper unit
  tests in `apps/fgos/src/wiring/supervision.rs`; then `fgos coding test run --base <branch point>`.
- Pass: criteria 5 and 6 hold; no test weakened.

## Rollback

Revert the phase commit on the plan branch.
