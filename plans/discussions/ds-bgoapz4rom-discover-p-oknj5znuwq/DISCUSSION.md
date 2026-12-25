---
id: ds-bgoapz4rom
title: "Discovery: Four draft plans do not name their own Deliver row under source, so the row stays open after the plan is done"
status: open
source:
  - p-oknj5znuwq
created: 2026-12-24
case: wf-run-1798135108453-daf1f77c
---

# Discovery: Four draft plans do not name their own Deliver row under source, so the row stays open after the plan is done

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The harm the item describes (a row left open after its plan is done) can no longer happen for these four rows, because p-52qutnzrkv, p-i7e43pixcs and p-s6sggnota4 are wontfix and p-zigtvnhwgb is dropped. The coach plan is done; the other three plans are still draft and were not withdrawn, although the backlog review proposed 'withdraw the plan, close the row'. Adding a closed row under a plan's source would not meet the intent, so the literal Done-when no longer fits.

**Open: the missing point**

> Decide what remains of this item: (A) close it as overtaken, leaving the three draft plans as they are, where any of them revived later needs a new open row named under its source; or (B) withdraw some or all of plans 261118-1117, 261117-0831 and 261106-1216. The doctor plan 261106-1216 is P1, records about 2d of open work and was revised on 2026-12-12, which contradicts the review's 'untouched since 2026-11-06' basis for withdrawing it. No record read says whether keeping the three drafts after their rows were closed was intended.

**Evidence**

> plans/backlog-archive/p-52qutnzrkv-deliver-plan-261118-1117-external-ui-integration-multica.md:4 - status wontfix
> plans/backlog-archive/p-i7e43pixcs-deliver-plan-261117-0831-mail-frame-reword-remeasure.md:4 - status wontfix
> plans/backlog-archive/p-s6sggnota4-deliver-plan-261106-1216-doctor-readiness-only.md:4 - status wontfix
> plans/backlog-archive/p-zigtvnhwgb-deliver-plan-261122-2110-coach-agent-and-observe-views.md:4 - status dropped
> plans/261118-1117-external-ui-integration-multica/plan.md:4 - status draft; the frontmatter has no source list
> plans/261117-0831-mail-frame-reword-remeasure/plan.md:4 - status draft; the frontmatter has no source list
> plans/261106-1216-doctor-readiness-only/plan.md:4 - status draft, P1; line 6 records about 2d left and a 2026-12-12 revision
> plans/261122-2110-coach-agent-and-observe-views/plan.md:68 - source names the discussion and p-kmavlfevvu, not p-zigtvnhwgb; status done at line 4
> plans/reports/supervisor-261218-0713-wake-coach-closed-release-red.md:9 - the coach plan closed, p-zigtvnhwgb could not be set done, and dropping it was left to the secretary
> plans/261220-1727-goal-chain-themes-and-goals/reports/backlog-review-261220-1727.md:318 - proposes withdrawing the mail plan and closing its row; lines 540-541 say the same for the multica and doctor plans

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Four draft plans do not name their own Deliver row under source, so the row stays open after the plan is done
> 
> 
> # Why
> 
> The work-pull cutover of 2026-12-16 minted a "Deliver plan <dir>" row for each active plan that answered no item, but did not write that row into the plan's source list. A row is closed only by a done plan that names it under source. On 2026-12-17 plans 261030-1029 and 261021-1656 were set done; their rows p-vwx3tyruhf and p-juhjtvai27 stayed open, each raised a needs-judgement event (needs-missing), and backlog set --status done was refused with transition-not-allowed, condition plan-closed. A supervisor had to edit both plans by hand.
> 
> # Done when
> 
> Each of these plans names its row under source, or the plan is withdrawn and its row is dropped: 261118-1117-external-ui-integration-multica (p-52qutnzrkv), 261117-0831-mail-frame-reword-remeasure (p-i7e43pixcs), 261106-1216-doctor-readiness-only (p-s6sggnota4), 261122-2110-coach-agent-and-observe-views (p-zigtvnhwgb).
> 
> # Notes
> 
> Cheapest moment: when a planner next revises each draft. The two done plans were fixed in a5b80c1038. No code change is needed.

**Open point**

> Decide what remains of this item: (A) close it as overtaken, leaving the three draft plans as they are, where any of them revived later needs a new open row named under its source; or (B) withdraw some or all of plans 261118-1117, 261117-0831 and 261106-1216. The doctor plan 261106-1216 is P1, records about 2d of open work and was revised on 2026-12-12, which contradicts the review's 'untouched since 2026-11-06' basis for withdrawing it. No record read says whether keeping the three drafts after their rows were closed was intended.

Source: p-oknj5znuwq
