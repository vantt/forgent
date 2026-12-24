---
id: p-dwkqrwng6e
title: "Review contract: per-acceptance-line verdicts and finding evidence kind (coding pack, review-item)"
status: proposed
area: coding
workType: task
created: 2026-12-24
createdBy: agent:claude-noyb@fg-server
---

# Why

review-item judges a diff and a finding table but nothing checks the review against the plan's [core]/[debt-ok] acceptance lines, and a finding does not say whether its evidence was run or only read, what would show it wrong, or whether the change caused it. Archon's review contract (item_lines with met/not_met/not_checked and ran/read evidence; per finding if_wrong, met_in, cost_to_leave; a noticed list apart from findings; least_sure, safety_net, not_checked) shows the shape. Evidence: plans/reports/research-261224-1305-six-structural-differences-archon-vs-fgos.md point 3. Builds on p-fitrhijwu5 (finding table, done).

# Done when

1) review-item task-spec and packages/execution/rust/src/run_result/evidence.rs accept and check: itemLines [{line, verdict met|not_met|not_checked, how, evidence ran|read|none}] covering every acceptance line of the plan; per finding optional evidenceKind ran|read and ifWrong; a noticed list that feeds discoveredFrom. 2) One owning proof extends the existing review_gaps tests; no new guard, no new component. 3) docs/platform/workflow/spec.md RUL-WF-43 and the task-spec carry the new shape; changelog.d entry.

# Notes

Order from the owner choice of 2026-12-24: group (a) of three. RUL104: add fields inside the existing finding-table door, no new mechanism (L10). Unverified: whether plan-contract-check already exposes acceptance lines to the reviewer.
