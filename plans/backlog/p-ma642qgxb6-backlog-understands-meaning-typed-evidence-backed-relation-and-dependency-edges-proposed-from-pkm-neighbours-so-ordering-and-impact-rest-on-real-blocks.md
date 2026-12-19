---
id: p-ma642qgxb6
title: "Backlog understands meaning: typed, evidence-backed relation and dependency edges proposed from pkm neighbours, so ordering and impact rest on real blocks"
status: proposed
priority: P2
area: work-item
workType: task
created: 2026-12-19
createdBy: agent:claude-hj3c@fg-server
---

# Why

Today a row's dependsOn/parent edges are typed by hand and only checked for cycles. top-unblock and ready therefore rank on whatever edges people remembered to write: a missing edge hides a real blocker, a wrong blocking edge silently removes a row from ready. pkm (space `rows`) is used only for the add-time near-duplicate check (refuse >=0.956, advise 0.91-0.956). Measured in plans/261216-1503-rows-duplicate-threshold-measured-with-advice/reports/measure-advice-floor.md: below 0.90 advice reaches 76-99% of rows (noise), and two true duplicates that share a cause but not wording score 0.876-0.890 at ranks 3-174. Similarity is symmetric and says nothing of direction or cause, so pkm can generate candidates but cannot decide a dependency.

# Done when

One plan (draft) covers all use cases below, phased so each phase is independently landable. Principle fixed by the owner discussion of 2026-12-20: pkm = candidate generator (recall); deterministic signals (explicit id mentions, authority component, footprint overlap) and a judging step give kind, direction and evidence; a machine may auto-write only NON-blocking edges; every blocking edge (dependsOn) is a proposal a person or the secretary confirms; the existing cycle check stays. A measure phase (recall@k of the already declared dependsOn edges among pkm neighbours) gates the pkm-dependent phases.

# Notes

Use cases (owner asked to gather all of them into ONE large plan):
A. Meaning: (1) related rows at `backlog add`, top-3 by rank not by score threshold, one-line reason; (2) duplicate-by-cause detection beyond wording; (3) cluster report over the ~480 open rows; (4) auto area/domain for `unplaced` rows via the `authority` space.
B. Relations and dependencies: (5) typed, directed, evidence-carrying edge proposals: dependsOn, relatesTo, duplicates, supersedes, parentOf, with a proposed state; (6) implicit links from prose (p-ids, plan dirs, D-ADR ids) as the deterministic baseline; (7) footprint/component collision between rows (link to resource-referee); (8) audit of declared dependsOn edges whose two ends share no meaning or component; (9) missing order between sibling rows of one parent.
C. Impact: (10) top-unblock over the fuller, confirmed graph; (11) hidden-blocker detection (many rows nearby wait on a row with no edge); (12) row-to-goal fit, flagging mission #3 drift (hypothesis, needs measure); (13) `backlog query order` explains why one row precedes another, naming edges and evidence.
D. Health: (14) stale rows semantically covered by a done plan; (15) split/merge candidates; (16) mark proposed edges stale when a row or edge changes; (17) graph-quality metrics (share of rows with no edge, ready rows with unfinished neighbours) to prove the direction works.
Suggested order for the planner to test, not binding: edge kind + proposed state + confirm door (5) with prose links (6) first; quick wins 1, 3, 10; measure-gated 2, 8, 11, 12; later 14-17.
Owner constraints: keep the plan `draft` (the fg-server supervisor would admit a ready one); propose-only for blocking edges; prior art first: `git log -S` on relatesTo/discoveredFrom/triage/computeImpact (the retired STR21 triage and discovery priority); one door (L10): extend the work-item door and the `rows` space, add nothing alongside. Read docs/platform/semantic-search/spec.md, docs/platform/agent-context-engine/spec.md section on the backlog duplicate check, docs/platform/work-state/spec.md, docs/platform/graph/spec.md, packages/work-item/contracts/backlog-door.v1.json.
