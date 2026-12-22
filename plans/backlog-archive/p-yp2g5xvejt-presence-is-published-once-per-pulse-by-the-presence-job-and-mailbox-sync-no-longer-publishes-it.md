---
id: p-yp2g5xvejt
title: Presence is published once per pulse by the presence job, and mailbox sync no longer publishes it
status: done
statusC: done
area: supervision
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

Plan 261221-1511 phase 06 stopped the watcher tick from publishing machine presence, but the scheduler job row `presence` names `fgos presence heartbeat`, a verb no phase has created, so the call in apps/fgos/src/wiring/mailbox_sync.rs (heartbeat_if_due) is still the only publisher and criterion 3's second half is open.

# Done when

The `fgos presence heartbeat` verb (or whichever verb the job row names) calls heartbeat_if_due once and is in the command manifest; the call in apps/fgos/src/wiring/mailbox_sync.rs is deleted in the same change; the scheduler's presence job runs it every pulse.

# Notes

Owner of the verb: the phase 05 change of the same plan (one-pulse unit). The delete of the mailbox_sync.rs call must land with the verb, never before it, or a machine with no cross-machine mailbox shows no presence and its claims look stale.
