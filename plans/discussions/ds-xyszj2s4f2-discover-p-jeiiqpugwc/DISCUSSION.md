---
id: ds-xyszj2s4f2
title: "Discovery: `fgos session read` of a lead shows a supervisor seat's output (wake-report writes) mixed into the lead's screen, so on-site reads of that lead cannot be trusted"
status: settled
source:
  - p-jeiiqpugwc
created: 2026-12-24
case: wf-run-1798132969785-9d612414
---

# Discovery: `fgos session read` of a lead shows a supervisor seat's output (wake-report writes) mixed into the lead's screen, so on-site reads of that lead cannot be trusted

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The mixed screen is not a cross-pane write or a wrong pane read. Claude Code 2.1.337 attached a bashEditDiff to the lead's own Bash call, showing supervisor-261208-0150-wake-drain.md, created by another seat in the shared main checkout while that call ran. The first branch of Done when is already proven by the two-pane test from df09e1085a.

## 4. Quyết định đã chốt

**D1**

> No change to session read or to seat placement: neither is at fault.

**D2**

> Record in the supervisor's screen-reading guidance and in the supervision spec that a file-change block under a lead's Bash call shows what changed in the shared checkout during the call, not who wrote it; regenerate the skill mirrors and add a changelog fragment.

**D3**

> Hiding these blocks in Claude Code is not required by Done when; whether a switch exists was not established.

## Hand-off

**Outcome (the item as written)**

> `fgos session read` of a lead shows a supervisor seat's output (wake-report writes) mixed into the lead's screen, so on-site reads of that lead cannot be trusted
> 
> 
> # Why
> 
> On 2026-12-08 01:17, 01:50 and 01:58 (+07), `fgos session read head:lead-forgent-261205-1709-stabil-d28ef` (pane claude-4lok@fg-server2, which `fgos identity resolve` maps to that lead role only) showed the lead's wait loop on release check c-36363-1796667195912 and, inside it, the lines `Created plans/reports/supervisor-261208-0150-wake-drain.md` with that report's text. That file was written by supervisor seat head-supervisor-forgent-1692 (attempt cmd_1796669378823_fbdf3cf6, 18:49:40-18:51:06Z), a separate session. Either the screen read returns text from another pane, or a supervisor seat's output reaches the lead's pane. The supervisor judges stuck/idle leads from this read, so a mixed screen can make it type into or replace the wrong session. Evidence: plans/reports/supervisor-261208-0150-wake-drain.md line 7 (first sighting), this wake's report.
> 
> # Done when
> 
> `fgos session read <role>` returns only the screen of the pane that role resolves to, proven by a test that runs two panes and reads one; or, if a seat really writes into another pane, the seat placement is fixed and the same test proves no cross-pane output.
> 
> # Notes
> 
> Seen by supervisor wakes 01:17 (noted, no action), 01:50 and 01:58. Both leads were live and busy; no action was taken on the mixed screen.
> 
> Reopened 2026-12-09 by the supervisor: the closing land of plan 261208-1813-no-waiting-on-people (99d2896b55) set this row done, but that plan's reports/closing.md names it open debt. Commit df09e1085a added the two-pane read test; the writer that mixes another seat's output into a lead's pane was never found.

**Verify command**

> cargo test -p fgos --test supervision_verbs session_read

**Evidence**

> .fgos/assignments/head-lead-forgent-261205-1709-stabil-d28ef-1/runs/01/protected/session/-home-vantt-projects-forgent/75a5f9f2-ab3b-43dd-b019-715e017f9cb2.jsonl:1158 - the lead's Bash wait loop on c-36363-1796667195912
> .fgos/assignments/head-lead-forgent-261205-1709-stabil-d28ef-1/runs/01/protected/session/-home-vantt-projects-forgent/75a5f9f2-ab3b-43dd-b019-715e017f9cb2.jsonl:1159 - that call's result at 18:50:55Z carries bashEditDiff creating plans/reports/supervisor-261208-0150-wake-drain.md with its text
> apps/fgos/src/wiring/supervision.rs:7485 - read_session resolves one session to one pane and reads only it
> apps/fgos/tests/supervision_verbs.rs:3551 - two-pane test for session read; it skips itself under the fgOS gate (not run here)
> plans/261208-1813-no-waiting-on-people/reports/closing.md:59 - the row stayed open only because the writer was unfound

Source: p-jeiiqpugwc

discussion: settled
