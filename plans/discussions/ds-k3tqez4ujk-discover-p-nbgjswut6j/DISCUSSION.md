---
id: ds-k3tqez4ujk
title: "Discovery: Owner questions: fewer, in the right place, and never stuck (umbrella over the questions, human-gate, supervision and plan-contract rows)"
status: settled
source:
  - p-nbgjswut6j
created: 2026-12-24
case: wf-run-1798141894852-1cb50c61
---

# Discovery: Owner questions: fewer, in the right place, and never stuck (umbrella over the questions, human-gate, supervision and plan-contract rows)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> p-nbgjswut6j is an umbrella that closes when its children close; the row carries no work of its own. Its scope and done conditions are stated, and no open point needs a person. The questions versus human-gate boundary is already written in both component specs. Still open: six rows whose parent is this row, p-3lnt76trsr (listed as a child, now parented to p-u6geosaqa2), and the merge-consent re-measure (p-ieorhtfdmv).

## 4. Quyết định đã chốt

**D1**

> No new plan is needed for the umbrella itself: the remaining work belongs to the open child rows and live-proof rows.

**D2**

> The spec-boundary condition is met.

**D3**

> The merge-consent fall is judged with the method and baseline of the merge-consent plan, criterion 5.

## Hand-off

**Outcome (the item as written)**

> Owner questions: fewer, in the right place, and never stuck (umbrella over the questions, human-gate, supervision and plan-contract rows)
> 
> 
> # Why
> 
> One theme cuts across at least six components, which is why it is hard to follow. (1) Too many asks: a land asks merge consent on 25 percent of recent commits (20 of 80 since 2026-12-08), decided on path class alone and not against the footprint of the approved plan; the Iron Law gate refuses a second time on the same class; fgos gate grant overlaps fgos questions answer. (2) False or misplaced questions: a checkpoint files a false question for a plan set ready after landing as draft, a land carrying several plans files a both-sides question under the wrong plan, the moot-question drain cancels a live one. (3) Stuck questions: a renamed head cannot ack, a confined head's shell request stalls a plan, the plan contract check cannot see an acked question. Components: questions owns the record and its states; human-gate owns whether a step needs a human and the grant; they stay two components (record versus decision).
> 
> # Done when
> 
> Every child row is closed or carries a named reason to stay open, the merge-consent volume is measured again after the fix and has fallen, and the two component specs state the questions versus gate boundary in one place.
> 
> # Notes
> 
> Umbrella only: no work is done on this row itself, it closes when its children close. Children: p-siwamt2owf p-truxvrpyto p-wgbzcazoak p-pklgqkqglz p-tdsq6msanu p-3inolwgcni p-hzs2roh4y3 p-4kok5xzswe p-3lnt76trsr p-43k6sgxn66 p-grjglnhv4p p-l24jwxltkb p-tqbcrown4m p-djznnfrbbe plus the merge-consent row and the spec-boundary row opened with it. Discussion ds-5i3t6na4ym (settled 2026-12-18) is the history.

**Verify command**

> test -d plans/backlog && ! rg -q -e '^parent: p-nbgjswut6j$' -e '^id: (p-ieorhtfdmv|p-3lnt76trsr)$' plans/backlog

**Evidence**

> plans/backlog/p-nbgjswut6j-owner-questions-fewer-in-the-right-place-and-never-stuck-umbrella-over-the-questions-human-gate-supervision-and-plan-contract-rows.md:21 - done when children are closed or carry a reason, merge-consent volume is re-measured and lower, and both specs state the boundary
> plans/backlog/p-nbgjswut6j-owner-questions-fewer-in-the-right-place-and-never-stuck-umbrella-over-the-questions-human-gate-supervision-and-plan-contract-rows.md:25 - umbrella only, no work is done on the row
> docs/platform/human-gate/spec.md:49 - the boundary and verb table are stated here
> docs/platform/questions/spec.md:52 - the same boundary and verb table are stated here
> plans/261218-1049-merge-consent-plan-footprint/plan.md:116 - the re-measure over 80 non-merge commits is a live-proof criterion
> plans/backlog/p-ieorhtfdmv-live-proof-merge-consent-by-plan-footprint-re-measure-over-80-non-merge-commits.md:3 - the re-measure row is still in the open backlog
> plans/261219-2357-owner-questions-fewer-right-place-never-stuck/reports/lead-261220-0300-close.md:17 - p-3lnt76trsr and p-siwamt2owf were split out for an owner design decision and the umbrella was kept open
> plans/261219-2357-owner-questions-fewer-right-place-never-stuck/plan.md:104 - the other children were outside that plan
> plans/backlog.md:145 - the umbrella is still proposed; its earlier plan is done

Source: p-nbgjswut6j

discussion: settled
