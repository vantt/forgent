---
id: p-zhrxtog5j2
title: "Redesign supervision as a whole: the supervisor was meant to be the rescue agent and now needs rescuing itself"
status: proposed
area: supervision
workType: task
created: 2026-12-28
createdBy: agent:claude-5ifu@fg-server2
---

# Why

The supervisor was set up as the agent that unblocks the system. It now also carries routine deterministic work, stays busy, gets stuck, and a hand-opened owner session has to rescue it.

# Done when

One owner-approved design states what code does alone, when an agent is started to rescue, what that agent may and may not do, who notices when the rescuer or the scheduler fails, and what each of keeper, watcher, supervisor, secretary and the hand-opened supervisor lead becomes; the pieces to build or remove have their own rows.

# Notes

Owner direction 2026-12-28: the initial intent is that the supervisor IS the rescue agent, so review the design holistically rather than add another rescuer on top. Points raised in chat, not yet decided: keep code always on and start an agent only on an incident; the rescuer needs full host rights with a stated forbidden list (push, deleting unmerged branches, deleting store data); it should be able to run on another provider so a usage limit does not take both; a cap of attempts per incident, then tell the owner; check what restarts the scheduler that runs the keeper. Evidence: 1216 of 1565 supervisor wakes in 7 days needed nothing (plans/reports/research-261226-1455-keeper-event-action-map.md, section 6 lists what the owner session rescued). Earlier work to start from: discussion ds-2codhmcri4 (watcher, keeper, supervisor roles; on this machine, not committed). Related: M5 and M6 of plans/reports/analysis-261225-0824-lead-workflow-design-review.md.
