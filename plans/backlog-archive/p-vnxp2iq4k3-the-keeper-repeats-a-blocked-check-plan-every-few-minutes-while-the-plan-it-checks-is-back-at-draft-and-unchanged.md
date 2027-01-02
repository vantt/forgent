---
id: p-vnxp2iq4k3
title: The keeper repeats a blocked check-plan every few minutes while the plan it checks is back at draft and unchanged
status: done
statusC: done
area: supervision
workType: task
created: 2026-12-26
createdBy: supervisor:fgos-cxc6@fg-server2
---

# Why

On 2026-12-26 on fg-server2 the lead of plan 261226-1756-store-fast-front returned the plan to draft after check-plan answered blocked. Its two coding/deliver cases, wf-run-1798286877181-6063bf08 and wf-run-1798286879841-fc5fa20b, stayed open for the recheck. The keeper then dispatched check-plan again on both about every 4 minutes. By 12:22Z each case had four settled runs, all blocked, and a fifth reserved, with 9 of 14 approved dispatches left. Each settle also raised a session-no-result event that woke the supervisor for nothing.

# Done when

After check-plan settles blocked, the keeper does not dispatch it again on that case until the plan it checks has changed or is running again, and fgos supervisor records names that hold. A recheck after a revised plan is still dispatched, and an owning test covers both cases.

# Notes

Seen from fgos supervisor records (check-plan start actionable on both cases) and the unit runs under .fgos/assignments (first unit-run-1798286894242-5ef40620, latest unit-run-1798287605510-4c17b2d4). The code path was not traced. Related: p-lhy2h66e5n is the same repetition for review-item, where the entry condition is also wrong; p-la6ia2vyvh is the same repetition for a discovery run. One rule for a blocked activity on an unchanged case may answer all three.
Seen further by 2026-12-26T12:35Z: both cases have used 9 of 14 dispatches. Two extra facts. (1) The keeper reserved the same activity twice on each case about 18 seconds apart while the first run was still open (12:30:58Z and 12:31:16Z in wf-run-1798286877181-6063bf08, 12:30:59Z and 12:31:17Z in wf-run-1798286879841-fc5fa20b), so one case can lose two dispatches per round. (2) In the second case check-plan settled pass at 12:25:35Z although the plan was draft, and the keeper then moved on to review-item with no implement-item run; that is the repetition of p-lhy2h66e5n.
