---
id: p-bmevpqizvw
title: Replacing an idle lead would end its other runs, because a lead's ticket runners live in the lead's own process scope
status: proposed
area: session-host
workType: task
created: 2026-12-24
createdBy: supervisor:fgos-uecz@fg-server
---

# Why

A lead that cannot be woken by typing or mail is replaced with session stop and session start. When one of its tickets has settled unread and another still runs, the stop would take the running one with it, so the supervisor must either lose that work or leave the settled phase unread.

# Done when

Stopping or replacing a lead leaves its running run and land tickets alive and the new lead reads them to their outcome, or session stop refuses and names the running tickets.

# Notes

Read on 2026-12-24 for plan 261224-0813: ticket runner c-6436-1798086638900 and the lead's supervisor share scope fgos-run-cmd_1798086391657_1cff4b12. The stop was not tried, so the loss is inferred from the shared scope. Same cause for a supervisor rotation: p-7ucuarysia. Why the wake failed: p-7r4yxkqx3e.
