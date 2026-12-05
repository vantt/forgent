# Phase 3: Admission holds on the verdict's named findings

Status: done (landed 8796167308, 2026-12-06; report reports/lead-261206-0116-phase-03-admission-uses-verdict.md). Capability: code:implement. Decisions: D3, D4, D15, D21; criterion 3.

## Inputs
- Phase 1 on main: `portfolio_verdict`.
- `packages/supervision/rust/src/portfolio.rs`: `admissible` (l.462), `admission_hold` (l.473), `running_overlaps`, `active_overlaps`.
- `packages/supervision/rust/src/wake.rs` `admit_ready` (l.499-610), and the read view behind `fgos supervisor plans`.
- `packages/supervision/rust/tests/wake.rs`, `tests/portfolio.rs`.

## Footprint
`packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/src/wake.rs`, `packages/supervision/rust/tests/wake.rs`, `packages/supervision/rust/tests/portfolio.rs`, `plans/261205-2218-work-pull-one-order-for-preparation-and-admission/reports/verdict-vs-today.md`.

## Steps
1. `admission_hold` keeps `held-other-machine:<host>` and `held-blocked` (a blocker not yet `done` is a wait, not a conflict, per D1). It replaces its own footprint rule with the plan's blocking findings from one `portfolio_verdict` call per wake, reported as `held-<code>` (for example `held-cycle`, `held-dangling-edge`, `held-footprint-empty`). `footprint_problem` stays only if the verdict uses it; otherwise delete it.
2. `admit_ready` computes the verdict once before its loop and passes it down. Overlap advice in `fgos supervisor plans` comes from the verdict's advisory findings; `running_overlaps`/`active_overlaps` are deleted, and every caller is moved in this change (L10).
3. Run the new rule over the live `plans/` tree and write `reports/verdict-vs-today.md`: each plan whose admission answer changes, and why. Any change is a real finding to fix in that plan, never by loosening the ruleset.
4. Tests in `tests/wake.rs`: a ready plan in a cycle is held `held-cycle`, and judgement is raised; an overlapping ready plan is admitted and the overlap is reported. Existing hold tests keep their assertions, with codes renamed where the verdict names them.

## Verify
`cargo test -p fgos-supervision` passes. `reports/verdict-vs-today.md` exists and lists zero changes, or each
change with its finding.

## Rollback
`git revert` the phase commit.
