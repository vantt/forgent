---
id: ds-a2c2rxw4i6
title: "Discovery: Owner questions: fewer, in the right place, and never stuck (umbrella over the questions, human-gate, supervision and plan-contract rows)"
status: settled
source:
  - p-nbgjswut6j
created: 2026-12-24
case: wf-run-1798141831031-84d65af6
---

# Discovery: Owner questions: fewer, in the right place, and never stuck (umbrella over the questions, human-gate, supervision and plan-contract rows)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Umbrella row, no implementation of its own, so nothing needs shaping. Already done: plan 261219-2357, the merge-consent-by-plan-footprint land (777fcb15b7), and the boundary paragraph in both component specs. Still pending: the open child rows and the merge-consent re-measure on an activated release, which is missing evidence and not an open design question. When closing, note that p-3lnt76trsr is listed as a child but its parent is p-u6geosaqa2, that p-pvtvpzcj3t has this parent but is not listed, and that p-siwamt2owf is wontfix.

## 4. Quyết định đã chốt

**D1**

> The row carries no work of its own and closes when its children close (the row's Notes).

**D2**

> Children that need their own design decision are settled on their own rows and do not block a verdict on the umbrella.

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

> test -z "$(rg -l '^parent: p-nbgjswut6j$' plans/backlog)" && ! ls plans/backlog/p-ieorhtfdmv-*.md >/dev/null 2>&1

**Evidence**

> plans/backlog/p-nbgjswut6j-owner-questions-fewer-in-the-right-place-and-never-stuck-umbrella-over-the-questions-human-gate-supervision-and-plan-contract-rows.md:25 - umbrella only, closes when its children close
> docs/platform/human-gate/spec.md:49 - one boundary, one verb per act: questions records answers, human gate only judges grants
> docs/platform/questions/spec.md:52 - the same boundary statement and table
> docs/platform/questions/spec.md:142 - fgos gate grant --ask was removed; questions answer is the one verb for a gate's ask
> plans/261219-2357-owner-questions-fewer-right-place-never-stuck/plan.md:52 - that plan is done and keeps the umbrella open because most children are outside it
> plans/backlog/p-ieorhtfdmv-live-proof-merge-consent-by-plan-footprint-re-measure-over-80-non-merge-commits.md:20 - merge-consent volume re-measure is still proposed and needs an activated release
> plans/discussions/ds-5i3t6na4ym-gate-question-quality-and-routing/DISCUSSION.md:33 - remaining items of the history discussion were moved to p-grjglnhv4p and p-l24jwxltkb

Source: p-nbgjswut6j

discussion: settled
