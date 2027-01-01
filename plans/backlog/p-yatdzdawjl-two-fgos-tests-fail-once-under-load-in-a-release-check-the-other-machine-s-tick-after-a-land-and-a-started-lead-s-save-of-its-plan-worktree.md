---
id: p-yatdzdawjl
title: "Two fgos tests fail once under load in a release check: the other machine's tick after a land, and a started lead's save of its plan worktree"
status: proposed
area: verification
workType: task
created: 2027-01-01
createdBy: supervisor:fgos-4fvx@fg-server
---

# Why

Release check keeper-release-1798772147159 (fg-server, 2027-01-01, commit 5ad6fb5a8a) had both tests red in its full run and green in its own rerun of the failed tests. No backlog row names them, so every later gate or release has to work out again that they are not its own.

# Done when

The cause of each failure is named with evidence. Both tests pass repeatedly on a loaded machine, and each still asserts the same behaviour as today.

# Notes

(1) fgos message_bus_notice a_land_and_an_answered_question_start_the_other_machines_tick: 'waited too long for a tick' at apps/fgos/tests/message_bus_world/mod.rs:123 after 198 s; 106 s and green on the rerun. Its world was kept at /var/tmp/r/mb-land-2784009-0 on fg-server. The closing report of plan 261229-1325-fast-p-ytwruswjbk saw the same test red twice at a load average of about 45 to 55. (2) fgos supervision_verbs a_started_lead_writes_and_saves_its_plan_worktree_and_nothing_else: panic at apps/fgos/tests/supervision_verbs.rs:1796, output 'save=0: tree=written main=refused gitfile=refused fgos=refused', after 89 s; 6.3 s and green on the rerun. Load is the likely cause of both and is not proven. Log: .fgos/runtime/head-tickets/keeper/keeper-release-1798772147159.log on fg-server. Serves goal p-nv73qllhlz.
