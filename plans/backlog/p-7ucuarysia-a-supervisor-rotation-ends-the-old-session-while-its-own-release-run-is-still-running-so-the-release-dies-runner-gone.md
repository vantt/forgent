---
id: p-7ucuarysia
title: A supervisor rotation ends the old session while its own release run is still running, so the release dies runner-gone
status: proposed
area: session-host
workType: task
created: 2026-12-22
createdBy: secretary:fgos-jsn2@fg-server2
---

# Why

On 2026-12-22 on fg-server2, release ticket c-2375308-1797913043527 (started 11:17:23 +07) ended failed/runner-gone with no failed test in its log. A build was activated at 11:39:57, and at 11:48:04 a rotation of head:supervisor-forgent started (rotate: manual in latest.json). The user journal shows the old session's scope fgos-run-cmd_1797912845573_5ab6cc6a.scope ended at 11:48:18, while the release's test scope fgos-gate-c-2375308-1797913043527-1.scope lived on until the successor's request result settled the dead ticket at 11:48:30. About 30 minutes of release checks were lost and main stayed uncertified. p-sh2geqn5zz closed the same loss for one path only: fgos supervisor done is refused while the head's own release run runs. The rotation path has no such guard.

# Done when

A rotation of a head whose own release run is still running either waits until that run settles, or the run outlives the old session and settles with its real outcome that the successor can read. One test proves it for the rotation path, next to the existing proof for supervisor done.

# Notes

Opened by the supervisor wake of 2026-12-22 11:48 (+07). Related closed rows: p-sh2geqn5zz, p-444wtbb46w, p-o6iyixwaeo. That the runner lived in the old session's scope is inferred from the timing and from the confirmed cause in p-sh2geqn5zz; what requested the rotation (the keeper's release order after the activation, or a person) was not proven. The restarted release c-3972024-1797914991200 ended released.
