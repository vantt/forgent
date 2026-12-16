# Phase 9: Integration

Re-plan 2026-12-17: no hold. Runs after phase 8.

Status: ready. Capability: code:test. Criterion 9; checks every criterion on the combined tree.

## Inputs
- Every phase of this plan on main. Acceptance criteria 1-13 in `plan.md`.

## Footprint
`plans/261205-2218-work-pull-one-order-for-preparation-and-admission/reports/integration.md`.

## Steps
1. On the integrated branch: `cargo test --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `npm test`, judged as no new red against the branch point (D-ADR0086). `fgos release check --worktree` is a lead-only verb; a plain session runs its checks by hand.
2. Run each criterion's check command from `plan.md` and record its output, pass or fail, in `reports/integration.md`.
3. Read the live portfolio with the branch's host (`npm run fgos:dev -- supervisor plans --json`) and record the admission answers; the cutover after-file waits on the landing session's host steps.

## Verify
`reports/integration.md` shows the gate green and all thirteen criteria passing.

## Rollback
Nothing to undo: this phase writes only its report.
