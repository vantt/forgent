# Phase 12: General plan contract, wave optional

Decision: OS-D21 (1): a plan, from fgOS or another system, follows only the general contract (outcome, phases,
dependencies, footprint, done criteria, status); `wave` is derivable. The planner decided it is optional, all or none
per table (plan.md "Decided here").

## Inputs

- `domains/coding/rust/src/plan/rules.rs` (phase table shape: `valid_wave`, "wave must be an integer from 1"; the
  order and overlap judgement is sent to `fgos resource-check --plan`), `read.rs` (`vocabulary()`).
- `packages/supervision/contracts/plan-vocabulary.v1.json` (`tableColumns` lists `wave` as required).
- `packages/supervision/rust/src/portfolio.rs` (`Phase.wave: u32`, `PlanRefusal::WaveInvalid`) and
  `portfolio_verdict.rs` (`units_of_phases` sends `layer: Some(wave)`).
- `packages/resource-referee/rust/src/catalog.rs` (`declared_layers_valid`: vacuous when no unit declares a layer,
  `layer-missing` when some do) and `packages/graph/rust/src/analysis.rs` (`layers_under_exclusions`); read only.
- `apps/fgos/src/wiring/resource_check.rs` `render` (prints `wave N: ...` for a plan); read only.
- `core/skills/_shared/plan-contract.md` §4.

## Footprint

`domains/coding/rust/src/plan/rules.rs`, `domains/coding/rust/src/plan/read.rs`,
`domains/coding/rust/tests/plan_check.rs`, `packages/supervision/rust/src/portfolio.rs`,
`packages/supervision/rust/src/portfolio_verdict.rs`, `packages/supervision/rust/tests/portfolio.rs`,
`packages/supervision/contracts/plan-vocabulary.v1.json`, `core/skills/_shared/plan-contract.md`.

## Steps

1. Vocabulary: `wave` stays a known column but is no longer required (a table may omit it).
2. Supervision portfolio reader: `Phase.wave` becomes optional; an empty cell or a missing column is `None`, a
   non-integer is still `phase-wave-invalid`. `units_of_phases` sends `layer: None` for it, so the referee judges
   order and overlap from dependencies and footprints alone and its graph layers are the computed waves.
3. Coding plan check: accept an empty wave cell; a written wave is checked as today. A table that mixes written and
   empty waves is refused by the referee's `layer-missing`, which the check already reports by name.
4. `plan-contract.md` §4: `wave` optional, all or none; when absent, `fgos resource-check --plan` prints the
   computed waves, and a lead runs phases by those. Do not touch `scripts/plan-contract-check.mjs` (retired by plan
   `261217-2109`).

## Verify

`cargo test -p fgos-coding --test all plan_check`, `cargo test -p fgos-supervision --test portfolio`, plus
`fgos coding test run --base <branch point>`. Pass: a table with no waves passes and `resource-check --plan` lists its
computed waves (a footprint overlap puts two independent phases in different waves); a written wave that breaks a
dependency still fails; a mixed table fails naming `layer-missing`; `fgos coding plan check --all` reports no new
errors on existing plans.

## Rollback

Revert the phase commit; tables with waves never depended on the change.
