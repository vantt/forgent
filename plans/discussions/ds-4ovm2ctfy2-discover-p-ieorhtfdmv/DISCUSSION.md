---
id: ds-4ovm2ctfy2
title: "Discovery: Live proof: merge consent by plan footprint, re-measure over 80 non-merge commits"
status: settled
source:
  - p-ieorhtfdmv
created: 2026-12-24
case: wf-run-1798080387677-45b2ca13
planner: head:planner-ds-4ovm2ctfy2
host: fg-server2-jdp2bv
---

# Discovery: Live proof: merge consent by plan footprint, re-measure over 80 non-merge commits

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The change is landed and released; what remains is for the supervisor to measure the next 80 non-merge commits after a carrying release activates and record the result in the source plan's reports directory. No product decision is open.

## 4. Quyết định đã chốt

**D1**

> The window starts at the first activation of a release carrying 777fcb15b7 (the CHANGELOG lists the change in v0.2.0-rc.46), not at the latest activation.

**D2**

> Report the number of high commits in the window (comparable with 20 of 80 before), then how many of those lands asked and how many ran under approved-scope.

**D3**

> The result goes into plans/261218-1049-merge-consent-plan-footprint/reports/, as plan criterion 5 states.

## Hand-off

**Outcome (the item as written)**

> Live proof: merge consent by plan footprint, re-measure over 80 non-merge commits
> 
> 
> # Why
> 
> Plan 261218-1049-merge-consent-plan-footprint landed (777fcb15b7). Its criterion 5 is provable only on the activated release: high merges inside an admitted plan footprint should decide auto with reason approved-scope.
> 
> # Done when
> 
> After a release carrying 777fcb15b7 activates, the supervisor measures the next 80 non-merge commits on main and records how many high merges asked versus ran under approved-scope, compared with the plan's before-measure.
> 
> # Notes
> 
> Owner: supervisor. Source: plans/261218-1049-merge-consent-plan-footprint/reports/lead-261218-1641-merge-consent-plan-footprint-closing.md. Also re-run criterion 4 proof (fgos doc locate --draft 'merge consent plan footprint' returns the human-gate spec) once the doc-locate index is ready; at land it answered partial: index starting.

**Verify command**

> grep -l approved-scope plans/261218-1049-merge-consent-plan-footprint/reports/*remeasure*.md

**Evidence**

> plans/261218-1049-merge-consent-plan-footprint/plan.md:116 - criterion 5 names the live proof, its owner, the 80-commit window, the method and the reports directory
> plans/261218-1049-merge-consent-plan-footprint/plan.md:53 - before-measure: 20 of the last 80 non-merge commits were high
> plans/261218-1049-merge-consent-plan-footprint/reports/lead-261218-1641-merge-consent-plan-footprint-closing.md:58 - follow-up: supervisor re-measures and records it in the plan's reports/
> CHANGELOG.md:119 - the approved-scope behaviour is listed under v0.2.0-rc.46 (heading at line 116)
> packages/human-gate/rust/src/decide.rs:88 - an auto inside the approved scope records the reason approved-scope:<source>
> docs/platform/human-gate/spec.md:255 - grants and asks are recorded as human-gate.auto and human-gate.asked, so both sides of the count have a record

Source: p-ieorhtfdmv

discussion: settled
