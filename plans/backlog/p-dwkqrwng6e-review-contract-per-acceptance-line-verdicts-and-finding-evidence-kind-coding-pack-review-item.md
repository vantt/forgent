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

1) review-item task-spec and packages/execution/rust/src/run_result/evidence.rs accept and check: itemLines [{line, verdict met|not_met|not_checked, how, evidence ran|read|none}] covering every acceptance line of the plan; per finding optional evidenceKind ran|read and ifWrong; a noticed list that feeds the worker-discovered-work report channel (RUL45 (worker-discovered work reports), docs/platform/runner/subcomponents/h-6979005beaf7/spec.md: once per run, fail-safe, untrusted, capped and deduplicated). 2) One owning proof extends the existing review_gaps tests; no new guard, no new component. 3) docs/platform/workflow/spec.md RUL-WF-43 and the task-spec carry the new shape; changelog.d entry.

# Notes

Order from the owner choice of 2026-12-24: group (a) of three. RUL104 (better, not bigger): add fields inside the existing finding-table door, no new mechanism (L10). Unverified: whether plan-contract-check already exposes acceptance lines to the reviewer; whether the RUL45 (worker-discovered work reports) channel can carry a review's noticed entries without a new field (correction of 2026-12-24: there is no discoveredFrom door; the real one is RUL45 (worker-discovered work reports)).

Research evidence (2026-12-24; full text: plans/reports/research-261224-1305-six-structural-differences-archon-vs-fgos.md, point 3; also plans/reports/research-261224-1259-workflow-config-components-archon-vs-fgos.md section 8):

Archon side (archon-software-factory, read 2026-12-24; verdict.yaml, review.yaml, .shared/ask.md):
- The review node returns item_lines [{line, verdict met|not_met|not_checked, how, evidence ran|read|none}], one per acceptance line, enforced by output_format (additionalProperties false, retried on schema_unmet).
- Each finding carries evidence, evidence_kind ran|read, cost_to_leave, disagrees_with, met_in, if_wrong; the report also carries least_sure, safety_net, not_checked, reaches, nearest_case.
- The verdict node reads no code ("Trust each report for what it saw") and sorts every finding into inside (item not met), caused_by (this change made it wrong), or noticed (beside the item, filed, never returns the change).
fgOS side today:
- packages/execution/rust/src/run_result/evidence.rs (evidence_gaps, finding_table_gaps): review needs diff and verify refs in evidenceRefs, a finding table {id, severity P0-P3, route patch|decision-needed|defer, evidence, disposition}, only open P0/P1 blocks, placeholder words rejected; shape only, never proof (RUL-WF-43, docs/platform/workflow/spec.md).
- verify-receipt binds the tested tree digest (RUL-WF-13/15); validation is pinned to plan.md digest (RUL-WF-44); independence-blind guard.
- Gap: no field covers the plan's acceptance lines; no per-finding ran/read; no if_wrong; no inside/caused_by/noticed origin (route is a handling, not an origin). Commit 229a9b8f74 added the finding table (row p-fitrhijwu5).
Where fgOS is already ahead (do not copy): digest-bound receipts, machine rejection of empty or fake evidence. Do not copy "verdict reads no code".
Unverified: does plan-contract-check hand the acceptance lines to the reviewer; can the RUL45 (worker-discovered work reports) channel (not discoveredFrom, which is not a door in this repo) carry a noticed entry without a new field.
Ideas parked, not part of this row unless the owner picks them: none.
