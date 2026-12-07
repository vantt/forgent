---
id: p-sh2geqn5zz
title: Supervisor release run tickets still end runner-gone after p-444wtbb46w closed
status: done
priority: P1
area: packaging-distribution
created: 2026-12-03
createdBy: supervisor:fgos-hkpk@fg-server2
---

# Why

On 2026-12-03 every supervisor `fgos release run` ticket on fg-server2 ended failed/runner-gone (about 20 tickets, last c-2984729-1796338606760 at 23:08Z), so no release has been cut from the supervisor door. p-444wtbb46w, which owned this, is marked done. Its notes show the tickets die when the supervisor wake ends with `fgos supervisor done` while the release is still running.

# Done when

A release started from a supervisor wake either outlives the wake and settles with its real outcome, or the supervisor door refuses to start one it cannot see through, and a test proves it.

# Notes

Opened by the supervisor wake 2026-12-04 06:07 (+07). The supervisor did not start a release this wake for that reason.

2026-12-05 17:40 (+07), supervisor: cause confirmed for ticket c-3979158-1796464953727 in `plans/reports/supervisor-261205-1734-release-run-runner-gone-wake-ended.md`. The runner ran inside the wake's systemd scope and died when the wake ran `supervisor done`; the next wake's request reaper then removed `release-check-<ticket>` while the gate's own scope still ran `npm test`. The fix has two parts: the runner of a long head request runs in its own scope, and the reaper checks the gate scope `fgos-gate-<ticket>-*` before removing the checkout (next to p-yzt2tjdtfi).

Plan 261205-1653 (2026-12-07): landed in 3162c89b15; supervisor done is refused while the head's own release run runs.
