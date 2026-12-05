# Phase 9: Integration

Hold (written as a hold, not a park: a parked phase blocks admission, backlog p-qo6dsjzbfu): do not start until `261205-1429-workflow-chaining-by-declared-artifacts` is `done`. Runs after phase 8, which waits on sets A and B.

Status: parked. Capability: code:test. Criterion 9; checks every criterion on the combined tree.

## Inputs
- Every phase of this plan on main. Acceptance criteria 1-13 in `plan.md`.

## Footprint
`plans/261205-2218-work-pull-one-order-for-preparation-and-admission/reports/integration.md`.

## Steps
1. In a linked worktree at main, the lead runs the host step `fgos release check --worktree <integration-worktree>` (`npm test` and `cargo test --workspace`).
2. Run each criterion's check command from `plan.md` and record its output, pass or fail, in `reports/integration.md`.
3. Wake the supervisor once on the live portfolio (`fgos supervisor plans`) and record the admission and preparation answers, with each jump's `why`.

## Verify
`reports/integration.md` shows the gate green and all thirteen criteria passing.

## Rollback
Nothing to undo: this phase writes only its report.
