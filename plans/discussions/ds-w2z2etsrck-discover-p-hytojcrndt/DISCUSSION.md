---
id: ds-w2z2etsrck
title: "Discovery: Live proof: a coach session runs confined on the activated release and lands its report"
status: settled
source:
  - p-hytojcrndt
created: 2026-12-25
case: wf-run-1798162417242-f904ff07
---

# Discovery: Live proof: a coach session runs confined on the activated release and lands its report

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> A live proof with no source change to make. The supervisor starts a probe coach on the activated release and confirms the three reads, then the lead runs the live test and notes the evidence on the row.

## 4. Quyết định đã chốt

**D1**

> The proof is owned by the lead; session start and stop are the supervisor's host steps.

**D2**

> The live file holds two cases; the second is criterion 7 of plan 261218-1003, which asks for it to be folded into this row, so a pass means both cases pass and neither is skipped.

**D3**

> Confirm before the run that the activated release carries bbc8a22ce1 (not verified in discovery).

**D4**

> The coach skill does not name `friction rank`, so the probe may need that command asked for explicitly.

## Hand-off

**Outcome (the item as written)**

> Live proof: a coach session runs confined on the activated release and lands its report
> 
> 
> # Why
> 
> Plan 261122-2110-coach-agent-and-observe-views is done on main (bbc8a22ce1). Its criterion 7 is [core][live-proof: lead], and phase 2's sandbox probe was skipped because a coach's on_wake lands its report on the real main; both are one named follow-up in reports/lead-261218-0428-closing-report.md.
> 
> # Done when
> 
> On an activated release carrying bbc8a22ce1, `fgos session start coach --name probe` shows a confined coach can run `fgos metrics query --def`, `fgos friction rank` and `fgos questions --answered`, then `FGOS_LIVE_COACH=1 node --test test/live/coach-run.live.mjs` passes once; the evidence is noted on this row.
> 
> # Notes
> 
> Owner of the proof: lead (per plan.md). Host steps (session start) are the supervisor's.

**Verify command**

> FGOS_LIVE_COACH=1 node --test test/live/coach-run.live.mjs

**Evidence**

> plans/backlog/p-hytojcrndt-live-proof-a-coach-session-runs-confined-on-the-activated-release-and-lands-its-report.md:20 - the done-when names the probe, the three reads, the live test and where the evidence goes
> plans/261122-2110-coach-agent-and-observe-views/reports/lead-261218-0428-closing-report.md:78 - the lead owns the follow-up; the supervisor runs the host steps
> plans/261218-1003-coach-transcript-read-grant/reports/lead-261218-1132-closing-report.md:59 - the same run proves this row and that plan's criterion 7
> test/live/coach-run.live.mjs:58 - the test is skipped without FGOS_LIVE_COACH=1, herdr and fgctl
> test/live/coach-run.live.mjs:177 - second case, transcript curation
> core/agents/coach.yaml:30 - on_wake runs the whole procedure and lands the report
> packages/session-host/contracts/head-permissions.v1.json:17 - metrics query is allowed in a persona's own cage
> packages/session-host/contracts/head-permissions.v1.json:34 - head, which coach inherits, allows questions reads

Source: p-hytojcrndt

discussion: settled
