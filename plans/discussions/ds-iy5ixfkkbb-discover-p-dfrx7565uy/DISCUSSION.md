---
id: ds-iy5ixfkkbb
title: "Discovery: Host steps handed to the landing machine by p2-small-faults-group3 have no done record"
status: settled
source:
  - p-dfrx7565uy
created: 2026-12-24
case: wf-run-1798137127125-79f02ce3
---

# Discovery: Host steps handed to the landing machine by p2-small-faults-group3 have no done record

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The done condition is explicit and the eleven items are enumerated in the group 3 closing report. The sync.log finding has no other row. The 12 s clause has two named outcomes: a fresh timing on the activated release meets it, or the owner changes the goal.

## 4. Quyết định đã chốt

**D1**

> Record each of the eleven items in the group 3 closing report as a table row '| <n> | done or dropped | <evidence> |'; an item whose work lives on in another open row is dropped there with that row id as evidence.

**D2**

> Time fgos doctor on the currently activated release before judging the goal; if it is over 12 s, ask the owner to change the goal or decide on further work. No agent changes the goal, and speeding doctor up is not part of this bookkeeping item.

**D3**

> State the outcome in the closing report as a line '12 s doctor goal: met' or '12 s doctor goal: changed by owner (q-<id>)'.

**D4**

> Open the sync.log row through the work-item door (fgos backlog add).

## Hand-off

**Outcome (the item as written)**

> Host steps handed to the landing machine by p2-small-faults-group3 have no done record
> 
> 
> # Why
> 
> The close-out lists eleven hand-off items and says the doctor time was not re-measured. Several have since been done by the supervisor on 2026-12-10 (release activated, doctor measured at 25 to 40 seconds against the 12 second goal) but nothing records it, and the sync.log finding has no row.
> 
> # Done when
> 
> Each of the eleven items is marked done or dropped with evidence in the close-out, the 12 second doctor goal is either met or the goal is changed by the owner, and the sync.log finding has its own row.
> 
> # Notes
> 
> Measured 2026-12-10 on release 6ec9f465ccbc: fgos doctor 39.8, 34.7 and 25.3 seconds.

**Verify command**

> f=plans/261208-1153-p2-small-faults-group3/reports/closing.md; test "$(grep -cE '^\| *(1[01]|[1-9]) *\| *(done|dropped) *\|' "$f")" -eq 11 && grep -qE '12 s doctor goal: (met|changed by owner \(q-[a-z0-9]+\))' "$f" && grep -rl 'sync\.log' plans/backlog | grep -v p-dfrx7565uy | grep -q .

**Evidence**

> plans/backlog/p-dfrx7565uy-host-steps-handed-to-the-landing-machine-by-p2-small-faults-group3-have-no-done-record.md:20 - done when all eleven items carry evidence, the 12 s goal is met or changed by the owner, and sync.log has its own row
> plans/261208-1153-p2-small-faults-group3/reports/closing.md:67-109 - the eleven hand-off items; none carries a done record
> plans/261208-1153-p2-small-faults-group3/reports/closing.md:57-58 - sync.log repeats Read-only file system event-store errors; a row may be worth opening; a search of plans/backlog and plans/backlog-archive for sync.log matched only this item
> plans/261209-0854-heads-records-and-doctor/reports/closing.md:26 - doctor estimate of 28 to 31 s not re-measured, 12 s goal not met
> plans/261207-1719-speed-stability-umbrella/reports/m2-doctor-time.md:16 - 140 s measured against 12 s, target not met
> plans/backlog-archive/p-eiwz6yypdg-some-legacy-calls-still-spawn-the-host-or-git.md:4 - status done; line 16 requires 12 s or owner acceptance, and no acceptance was found in the files searched
> plans/backlog/p-ssablbty6c-re-measure-fgos-doctor-wall-time-on-the-activated-release-h2-15-s-vs-12-s.md:20 - an open row already asks for a doctor wall time against 12 s
> plans/261208-1153-p2-small-faults-group3/reports/mailbox-measure.md:27 - the live head-mail suite of item 6 was deliberately not run

Source: p-dfrx7565uy

discussion: settled
