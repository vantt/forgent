---
id: p-jeiiqpugwc
title: "`fgos session read` of a lead shows a supervisor seat's output (wake-report writes) mixed into the lead's screen, so on-site reads of that lead cannot be trusted"
status: proposed
priority: P1
area: supervision
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-08
createdBy: supervisor:fgos-pkcf@fg-server2
---

# Why

On 2026-12-08 01:17, 01:50 and 01:58 (+07), `fgos session read head:lead-forgent-261205-1709-stabil-d28ef` (pane claude-4lok@fg-server2, which `fgos identity resolve` maps to that lead role only) showed the lead's wait loop on release check c-36363-1796667195912 and, inside it, the lines `Created plans/reports/supervisor-261208-0150-wake-drain.md` with that report's text. That file was written by supervisor seat head-supervisor-forgent-1692 (attempt cmd_1796669378823_fbdf3cf6, 18:49:40-18:51:06Z), a separate session. Either the screen read returns text from another pane, or a supervisor seat's output reaches the lead's pane. The supervisor judges stuck/idle leads from this read, so a mixed screen can make it type into or replace the wrong session. Evidence: plans/reports/supervisor-261208-0150-wake-drain.md line 7 (first sighting), this wake's report.

# Done when

`fgos session read <role>` returns only the screen of the pane that role resolves to, proven by a test that runs two panes and reads one; or, if a seat really writes into another pane, the seat placement is fixed and the same test proves no cross-pane output.

# Notes

Seen by supervisor wakes 01:17 (noted, no action), 01:50 and 01:58. Both leads were live and busy; no action was taken on the mixed screen.

Reopened 2026-12-09 by the supervisor: the closing land of plan 261208-1813-no-waiting-on-people (99d2896b55) set this row done, but that plan's reports/closing.md names it open debt. Commit df09e1085a added the two-pane read test; the writer that mixes another seat's output into a lead's pane was never found.
