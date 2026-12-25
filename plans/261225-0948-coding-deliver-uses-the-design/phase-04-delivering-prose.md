# Phase 4: delivering prose and task-specs

Capability: code:implement.

**Read:** `domains/coding/skills/fgos-coding-delivering/SKILL.md` and `references/fast-lane.md`,
`core/skills/fgos-workflow/references/leading-a-plan.md`, `domains/coding/task-specs/{implement-item,review-item}.md`.

## Steps
1. The delivering skill loses order already in `deliver.yaml`, the extra review for a normal slice (a high or
   critical slice keeps one more reader, the `red-team` agent), and gains the line to read both lead skills. The fast lane keeps its one review.
2. `leading-a-plan.md` keeps lookup material; each removed sentence is listed with its new place in `reports/`.
3. `implement-item` and `review-item` speak of plan and phase; their collaboration tables stay only where the workflow
   file does not already say it.

**Verify:** `npm run build:skills` and `fgos coding test run --base <branch point>`.

**Rollback:** revert the phase branch.
