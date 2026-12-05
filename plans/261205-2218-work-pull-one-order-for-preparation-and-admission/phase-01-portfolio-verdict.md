# Phase 1: Portfolio verdict through the referee, one door

Status: done (landed 2f11a8d377, 2026-12-05; report reports/lead-261205-2339-phase-01-portfolio-verdict.md). Capability: code:implement. Decisions: D3, D4, D8, D15; criteria 3, 4.

## Inputs
- `docs/platform/resource-referee/spec.md` and `packages/resource-referee/rust/src/lib.rs` (`evaluate(facts, ruleset, policy)`, `Class::{Blocking, Advisory}`).
- `apps/fgos/src/wiring/resource_check.rs`: `units_of_plan` (l.459), `collide` (l.503), `graph_input` (l.608), `evaluate_units` (l.797), `check_claim_availability` (l.853), `DEFAULT_POLICY` (l.45). This is the facts builder that moves down.
- `packages/supervision/rust/src/portfolio.rs`: `Plan`, `footprint_problem`, `plan_overlaps`, `admission_hold`.
- `packages/host-runtime/contracts/command-manifest.json`, the `resource-check` entry (l.6565).

## Footprint
`packages/supervision/rust/src/portfolio_verdict.rs` (new), `packages/supervision/rust/src/lib.rs`, `packages/supervision/rust/Cargo.toml`, `packages/supervision/rust/tests/portfolio_verdict.rs` (new), `apps/fgos/src/wiring/resource_check.rs`, `packages/host-runtime/contracts/command-manifest.json`, `Cargo.lock`.

## Steps
1. Move the facts builder (units, collisions through `fgos-write-scope`, graph input through `fgos-graph`, the id table) from the wiring into `portfolio_verdict.rs` in `fgos-supervision`. Add the `fgos-graph` and `fgos-resource-referee` dependencies; supervision is T8 and both are T0, so the layering holds (`test/architecture.test.mjs`).
2. Add `portfolio_verdict(plans: &[Plan], focus: Option<&str>) -> Verdict`. It builds one unit per plan: `claims` are the footprint as `path` claims for `ready`/`running` plans only, and `dependsOn` is `blockedBy`. Every plan dir under `plans/` (any status) is a node, so a `blockedBy` naming a `done` plan is not dangling. No `layer` is set (D8). With `focus`, findings are filtered to those naming that plan.
3. Ship the portfolio ruleset as data next to the function. Cycles, dangling edges, `footprint-empty` and `footprint-entry-invalid` are blocking; collisions between plans are advisory (D15). If the referee cannot class one of these as wanted, extend the referee's catalog in the referee crate (D3), never in supervision.
4. Make the wiring a caller: `--plan` and `--units` keep their outputs byte for byte, and they call the moved builder. Add `--portfolio [--plan <dir>]`: read every `plans/*/plan.md` through `read_plan`, call `portfolio_verdict`, and render as today. Exit codes stay the same as for the other modes (reject → `reject_exit()`).
5. Update the manifest's `invoke` line and add one example.
6. Tests. `tests/portfolio_verdict.rs` owns the behaviour: a cycle, a dangling `blockedBy`, an empty footprint and an invalid entry each reject by name; two overlapping active plans give `accept-with-advice`; a `blockedBy` on a `done` plan accepts. The wiring's `tests` module gets one `--portfolio` wiring case. The existing `--plan`/`--units` cases are unchanged.

## Verify
`cargo test -p fgos-supervision portfolio_verdict` and `cargo test -p fgos resource_check` pass;
`npm run fgos:dev -- resource-check --portfolio --json` on this checkout prints a verdict. Pass: all green,
and the existing resource-check tests are unchanged.

## Rollback
`git revert` the phase commit.
