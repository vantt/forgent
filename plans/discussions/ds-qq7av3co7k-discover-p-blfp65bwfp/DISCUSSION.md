---
id: ds-qq7av3co7k
title: "Discovery: Live proof: a small row sent through fgos supervisor fast-lane reaches main within 45 minutes, 2 sessions, 3 commits and no supervisor wake"
status: settled
source:
  - p-blfp65bwfp
created: 2026-12-24
case: wf-run-1798142583342-14e6a2c8
---

# Discovery: Live proof: a small row sent through fgos supervisor fast-lane reaches main within 45 minutes, 2 sessions, 3 commits and no supervisor wake

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row asks for one more live measurement of a real one-hunk row through fgos supervisor fast-lane. Plan 261222-1404 is done, keeps this row open, and restates the same four limits (45 minutes, 2 sessions, 3 commits, no supervisor wake) as its live-proof criterion 10. The only measurement recorded in the row is the 2026-12-22 one, which missed sessions and commits and could not confirm the wake.

## 4. Quyết định đã chốt

**D1**

> Keep the limits the row states. The redefinition in p-5cfa6vwl7u (20 minutes, no head session) awaits the owner's choice and does not apply to this measure.

**D2**

> Use a real small row that needs a code-writing worker, which satisfies both the row's one-hunk wording and criterion 10 of plan 261222-1404.

**D3**

> Count as the two earlier measures did: sessions are the lead plus out-of-process runs, commits are every commit on main for the row's plan from the verb commit on.

**D4**

> Attribute wakes through the fgos.supervisor.wake span subject (a queue event id or row id); a wake that cannot be attributed is reported as not confirmed.

**D5**

> A missed limit gets its own row, or is cited on an existing one that already covers it (p-5cfa6vwl7u covers the 2026-12-22 misses).

## Hand-off

**Outcome (the item as written)**

> Live proof: a small row sent through fgos supervisor fast-lane reaches main within 45 minutes, 2 sessions, 3 commits and no supervisor wake
> 
> 
> # Why
> 
> Criterion 15 of plans/261213-0816-fast-lane-and-unblocking is live-proof and owned by the supervisor. First trial, p-35tyozig4z on 2026-12-15: verb commit 660b87777d at 19:07:33, land ddd197a2b4 at 19:14:46, so about 7 minutes. History has 4 commits for it (plan, worker, land, close) against a limit of 3. Supervisor wakes occurred in that window and were not attributed to the row.
> 
> # Done when
> 
> One real one-hunk row is measured from the verb call to its land against all four limits, with sessions and wakes attributed to that row, and the numbers are recorded here; a limit that is missed gets its own row.
> 
> # Notes
> 
> Owner: supervisor. Measure with git log and fgos metrics query --kind fgos.supervisor.wake.
> 
> ## Measured 2026-12-22, release 8f76c99e47b6, row p-hajxjxbhzu
> 
> Time about 45 minutes (limit 45): at the limit. Sessions: 1 lead and about 5 out-of-process runs (limit 2): missed.
> Commits on main: 5 (limit 3): 34965038de, b079e9a09e, 9a09a10d5f, 9d363a2e4f, 4b3dfac8d2: missed. Supervisor wake:
> no raise ticket found, not confirmed. Owner answers: none. Details: plans/reports/fast-lane-261222-1724-redefinition-proposal.md.

**Verify command**

> test "$(grep -c '^## Measured ' plans/backlog/p-blfp65bwfp-*.md)" -ge 2

**Evidence**

> plans/backlog/p-blfp65bwfp-live-proof-a-small-row-sent-through-fgos-supervisor-fast-lane-reaches-main-within-45-minutes-2-sessions-3-commits-and-no-supervisor-wake.md:22 - done-when names the method, the four limits, attribution and where the numbers go
> plans/backlog/p-blfp65bwfp-live-proof-a-small-row-sent-through-fgos-supervisor-fast-lane-reaches-main-within-45-minutes-2-sessions-3-commits-and-no-supervisor-wake.md:28 - the 2026-12-22 measure: sessions and commits missed, wake not confirmed
> plans/261222-1404-fast-lane-writes-code-unattended/plan.md:118 - live-proof criterion 10 restates the four limits and records them in p-blfp65bwfp
> plans/261222-1404-fast-lane-writes-code-unattended/plan.md:14 - keepOpen holds p-blfp65bwfp open after the plan is done
> plans/backlog/p-5cfa6vwl7u-the-fast-lane-misses-its-own-limits-redefine-it-as-one-host-run-chain-with-no-head-session.md:21 - the redefinition awaits the owner's choice
> packages/supervision/rust/src/wake.rs:271 - the wake span carries the trigger's queue event id or row id as subject
> plans/261219-2354-fast-lane-hardening/reports/live-proof-261220.md:14 - earlier measure against the same limits, with the same way of counting
> domains/coding/skills/fgos-coding-delivering/references/fast-lane.md:6 - current steps of a fast-lane run

Source: p-blfp65bwfp

discussion: settled
