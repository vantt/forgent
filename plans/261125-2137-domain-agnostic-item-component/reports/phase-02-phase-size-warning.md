# Phase 2 report: phase-size warning

Status: DONE_WITH_CONCERNS

## Changes
- `core/skills/_shared/plan-contract.md` §4 "Size": a phase file with more than 8 numbered steps draws a warning, never an error.
- `scripts/plan-contract-check.mjs`: `countPhaseSteps` counts top-level numbered lines under `## Steps` (fenced code and indented lines ignored); `phaseSizeWarnings` warns per linked phase file above `PHASE_STEP_LIMIT` (8); wired into `checkPlanDir`'s `warnings`.
- `test/scripts/plan-contract-check.test.mjs`: one test, an 8-step fixture (silent) and a 9-step fixture (warned, no error).
- Renders `.agents/skills/_shared/plan-contract.md` and `plugins/fgOS/skills/_shared/plan-contract.md`: same two-line edit applied by hand (see concern).

## Verify
- `node --test test/scripts/plan-contract-check.test.mjs`: 60 pass, 0 fail.
- `node scripts/plan-contract-check.mjs --all`: new warnings only; the two errors (`261118-1117-external-ui-integration-multica`, `261123-0815-head-status-line-ak-land`) are not about phase size and predate this change.

## Concerns
- `npm run build:skills` was refused (`npm run` not allowed here), and `node scripts/build-skill-wrappers.mjs` fails with `rule-owner-unknown` for the packaging-distribution component and the coding, council and marketing domains (authority model unreadable in this sandbox). The two renders were edited by hand to match what the builder emits (source plus its header). `.claude/skills` has no copy of this file. Rerun `npm run build:skills` on a host where it works to confirm no diff.
- Existing phase files in other plans now show WARN lines (e.g. this plan's phase 5 has 9 steps).

## Review fixes

- `phaseSizeWarnings` now skips plans with status done or withdrawn and phase rows with status done or withdrawn (the same `HISTORICAL` set `checkPhaseTable` uses).
- New helper `phaseRowsOf(table)` returns `{id, file, status}` per row; `checkPhaseTable` and `phaseSizeWarnings` both use it, so row and title-link parsing exists once.
- New test: numbered lines inside a fenced block under `## Steps` are not counted; a done plan, a done phase row and a withdrawn phase row with 9 steps draw no warning; a ready plan with 9 steps still warns once.
- `node --test test/scripts/plan-contract-check.test.mjs`: 61 tests, 61 pass, 0 fail.
- `node scripts/plan-contract-check.mjs --all`: exit 1 from 2 failing plans that exist before this change and are not touched by it (261118-1117-external-ui-integration-multica, 261123-0815-head-status-line-ak-land). The phase-size warnings left are for live phases only (this plan's phase-05, plan 261201-1234 phase-08).
- `npm run build:skills`: NOT run. The sandbox refused the command ("requires approval") in this session. No file under core/skills was changed by this round, so no render in .agents/skills, plugins/fgOS/skills or .claude/skills is stale because of it; the lead should run it if it wants proof.
