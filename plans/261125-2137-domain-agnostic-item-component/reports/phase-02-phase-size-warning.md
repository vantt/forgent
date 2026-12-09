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
