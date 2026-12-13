---
id: p-w27du4imej
title: Review tsk-3x8's citation-drift baseline fix and self-fix any bugs found
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Review tsk-3x8's citation-drift baseline fix and self-fix any bugs found

Run a fresh code-review round over what tsk-3x8 just landed on main
(commits e4d71a09 "fix(tsk-3x8): re-key citation-drift baseline by
content, not line number" and 57533464 "docs(tsk-3x8): discovery research
+ plan"), and fix any real bugs the review surfaces directly, on this
item's own branch, with real verification -- not just a report.

Scope of the review: scripts/check-decision-citation-drift.mjs's
content-keyed baseline change (findingKey/baselineFromFindings/
findNewFindings, the kind:id:<line-text> key formula), the new `text`
field added to each finding object in findCitationDriftFindings/
findCitationFormatFindings, the regenerated
scripts/check-decision-citation-drift.baseline.json, and the new/changed
tests in test/scripts/check-decision-citation-drift.test.mjs. Look
especially for: correctness edge cases the fix's own regression tests may
not cover (e.g. a citation whose line text itself changes without the
citation moving, two identical citation lines in one file colliding
under the new key, whitespace-only line edits), any residual line-number
dependency left over from the old key formula, and whether the
migration (--write-baseline regen) actually matches what's committed on
main right now.

Goal: real bugs found and fixed on this item's own branch, verified with
a real runnable command (the same
`node --test test/scripts/check-decision-citation-drift.test.mjs`
surface, extended if the review adds new regression cases) -- not a
review report with no fix attached. If the review finds nothing real,
say so plainly rather than inventing a change to justify the round.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-6at
old status: blocked
kind: bug
deps: tsk-3x8
refs: none
