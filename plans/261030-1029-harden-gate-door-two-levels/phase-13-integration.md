# Phase 13: Integration: the combined tree, the closing gate, the closing report

The last wave. Proves the merge of all phases, not each phase alone, and leaves fg-server2 a branch it can land.

## Inputs (read first)

- `plan.md` Acceptance criteria, Unattended run, Landing; every phase file's Verify section.
- `core/instructions/ready-plan-runs-unattended.md` (Done means others can rely on it: no new red against the branch
  point; live-proof criteria go to the closing report as named follow-ups).

## Footprint

Create: the closing report at the path `fgos convention path --kind report --type closing --slug human-gate --plan
261030-1029-harden-gate-door-two-levels --json` answers (under `plans/261030-1029-harden-gate-door-two-levels/reports/`). Any fix the gate finds is made in the file of
the phase that owns it, recorded in the report.

## Steps

1. If phase 1's declare is still pending and the owner has answered, run it now (Host steps), then
   `fgos authority render` for the generated views; otherwise record it as the one blocker for land in the report
   (the authority check below then reports the unowned paths and nothing else).
2. Rebase the branch on `origin/main` (fetch first); resolve conflicts in the owning phase's files.
3. Full gate on the combined tree: `npm test`; `cargo test --workspace`; `cargo clippy --workspace -- -D warnings`;
   `node scripts/export-command-selectors.mjs --check`; `npm run build:skills` leaves no diff;
   `fgos authority check --diff origin/main`; `node scripts/plan-contract-check.mjs --plan plans/261030-1029-harden-gate-door-two-levels`;
   `fgos resource-check --plan plans/261030-1029-harden-gate-door-two-levels`. A red check that also fails on
   `origin/main` at the branch point is trunk red: record it with its owner, do not fix it here.
4. Measure: the spawn cost of one `fgos gate require` (p50, p95 over 20 calls) and of one `fgos approve` before and
   after, on this machine; net size `git diff --shortstat 74d843425c -- src bin` and the same for `packages apps`,
   `test`, `core domains`, `docs`.
5. Run every acceptance command of plan.md that is merge-provable; mark each pass or fail in the report.
6. Closing report: per acceptance criterion the evidence; the measures; the live-proof follow-ups for fg-server2
   (acceptance 9 and 12, the doctor run, the owner guide); any named debt under `## Named debt`; then push the branch.

## Verify

The report lists every `[core]` criterion that is merge-provable as passing with its command, and every
`[core][live-proof: fg-server2]` criterion as a named follow-up. `git status` is clean and the branch is pushed.

## Rollback

Nothing lands here. To abandon the branch, fg-server2 does not land it; the worktree is removed by the land door's
standing rule or `fgos worktree remove --delivered-to <ref>` only after delivery.
