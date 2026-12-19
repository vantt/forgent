---
id: p-fitrhijwu5
title: "Review verdict is only APPROVED or REJECT and a red check has no origin: a nit can block a merge, an inherited red can block a plan (coding pack, P2)"
status: done
statusC: done
priority: P2
area: coding
workType: task
created: 2026-12-18
createdBy: agent:claude-c4po@fg-server
---

# Why

domains/coding/task-specs/review-item.md answers only APPROVED or REJECT, so a minor note blocks a merge the same as a defect. Finding rows carry no severity, no route (patch, decision needed, defer) and no origin. A red check in the verify receipt does not say whether the branch introduced it, trunk already had it, the environment caused it, or the check was incomplete, although D-ADR0086 (closing gate measured against the branch point) already measures red against the branch point. Evidence: report plans/reports/analysis-261218-1406-fgos-vs-candidates-by-layer-harness-orchestration-workflow-skill.md sections 4 and 5 (three agents named finding adjudication independently; origin from the microsoft agentic-agile-template and Archon red_cause). Friction store has no record of this cost, so the benefit is review quality, not a measured delay.

# Done when

review-item output is a finding table with id, severity (P0 to P3, only P0 and P1 block), route (patch, decision-needed, defer), one-line evidence and a disposition; status blocked or missing evidenceRefs can never end APPROVED. The verify receipt carries an origin per red check (introduced, inherited, environment, incomplete) taken from the baseline D-ADR0086 (closing gate measured against the branch point) already computes; inherited red does not block the plan, introduced red does. One owning test per behaviour, and the review-cites-diff-and-verify guard still passes.

# Notes

Prior art to read first: domains/coding/task-specs/review-item.md, core/skills/_shared/driver-discipline.md (accepted/rejected/deferred already exists), guard review-cites-diff-and-verify, D-ADR0086 (closing gate measured against the branch point). Same files as the verify receipt schema: one door, change both in one plan (L10). Do not add a new persona or a new verify run (RUL104 (better, not bigger)). Related: report section 6 and ranking item 4 and 5.
