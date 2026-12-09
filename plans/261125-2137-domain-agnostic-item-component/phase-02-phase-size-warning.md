# Phase 2: Phase-size warning in the plan contract
Parked: land refused wal-record-too-large twice (p-emk3d4batf); the branch needs trunk merged and `land.regenerate` run and committed, which no lead or worker sandbox can run; lifts: supervisor

Status: ready. Capability: code:implement. Decision: ds-ubqlutna6r A8 (task-phase-size), kept by D37.

## Inputs
- `core/skills/_shared/plan-contract.md` §4 "Size".
- `scripts/plan-contract-check.mjs`, `test/scripts/plan-contract-check.test.mjs`.

## Footprint
- `core/skills/_shared/plan-contract.md`, `scripts/plan-contract-check.mjs`, `test/scripts/plan-contract-check.test.mjs`
- generated renders `.agents/skills/**`, `plugins/fgOS/skills/**`, `.claude/skills/**`

## Steps
1. In `plan-contract.md` §4 "Size", add: a phase file with more than 8 numbered steps draws a warning, never an error.
2. In `scripts/plan-contract-check.mjs`, count top-level numbered steps under a phase file's `## Steps` heading and warn above 8.
3. Add an 8-step fixture (silent) and a 9-step fixture (warned) to the existing test file.
4. Run `npm run build:skills`.

## Verify
`node --test test/scripts/plan-contract-check.test.mjs` passes; `node scripts/plan-contract-check.mjs --all` shows no new error.

## Rollback
`git revert` the phase commit and rerun `npm run build:skills`.
