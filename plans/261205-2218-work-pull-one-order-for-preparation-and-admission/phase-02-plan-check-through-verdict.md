# Phase 2: Plan contract check and planner rule use the portfolio verdict

Parked: Rust half landed (febabdb3f3); the script half (branch work-pull-one-order-for-preparation-and-admission/p02) waits for a release activated with phases 1 and 2a, because scripts/plan-contract-check.mjs runs the activated host, which does not yet know resource-check --portfolio; lifts: supervisor (release activation).

Status: parked (see the Parked line; report reports/lead-261206-0116-phase-02-plan-check-through-verdict.md). Capability: code:implement. Decisions: D3, D4, D15; criteria 4, 5.

## Inputs
- Phase 1 on main: `fgos resource-check --portfolio --plan <dir> --json`.
- `scripts/plan-contract-check.mjs`: `collidingPairs` (l.122-135), the same-wave and cross-plan rules (around l.157-167), and `invokeHost`/`resolveHostBin` (l.22, already used for `questions`).
- `core/skills/_shared/plan-contract.md` §4 (Footprint check) and §5 (Cross-plan footprint overlap).
- `test/scripts/plan-contract-check.test.mjs`.

## Footprint
`scripts/plan-contract-check.mjs`, `test/scripts/plan-contract-check.test.mjs`, `core/skills/_shared/plan-contract.md`, and the rendered copies `.agents/skills/**`, `plugins/fgOS/skills/**`, `.claude/skills/**` (rebuilt only by `npm run build:skills`).

## Steps
1. Cross-plan judgement: replace the hand-written write-scope comparison against other `ready`/`running` plans with one call to the host, `resource-check --portfolio --plan <dir> --json`, through `invokeHost`. Map its findings onto the check's output: advisory collision → the existing warning (same text shape); blocking findings → errors naming the code.
2. Same-wave judgement inside the plan: call `resource-check --plan <dir> --json` and drop the hand-written wave/overlap rule, so one function judges both (criterion 4). Keep the footprint-entry validity check only if the referee does not already report it; otherwise delete it.
3. When no host binary resolves (another project, or a bare checkout), the check says so by name and fails, as it already does for `questions`. It never falls back to the old rule.
4. `plan-contract.md`: §4 tells the planner to run `fgos resource-check --portfolio --plan plans/<dir>` before setting `ready`, next to the existing `--plan` step; §5 names the referee as the judge of cross-plan order and overlap, with overlap still a warning. Then run `npm run build:skills`.
5. Tests: one fixture portfolio (a cycle, a dangling `blockedBy`, an overlap) asserts the same finding codes that phase 1's `portfolio_verdict` test asserts. Retired hand-rule cases are listed in the commit body with the test that now owns each.

## Verify
`node --test test/scripts/plan-contract-check.test.mjs` passes, `node scripts/plan-contract-check.mjs --all`
shows no new error on main's plans, and `npm run build:skills` leaves no diff after a rerun.

## Rollback
`git revert` the phase commit.
