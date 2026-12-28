---
id: p-l3g343fgc6
title: A ticket that settles does not wake the idle lead waiting on it, and no supervision event reports the idle lead
status: proposed
area: supervision
workType: task
created: 2026-12-26
createdBy: supervisor:fgos-mbnq@fg-server
---

# Why

A lead ends its turn while its tickets wait, and relies on the runner to wake it when they settle. On 2026-12-26 the lead of plan 261226-0940 stopped at 10:38; its two tickets settled at 10:43 and 10:47, and it stayed idle until a supervisor wake at 12:03 found it. The supervision queue held no session-idle or lead-turn-ended event for it. Finished work then waits for as long as nobody looks.

# Done when

A lead that is idle when its ticket settles starts a new turn without anyone typing into it, or the supervision queue shows an event naming that lead within the watcher idle limit. A test covers a ticket that settles after the lead has ended its turn.

# Notes

The friction class settle-mail-does-not-wake-idle-head already had 7 records before this case. The lead later reported mail about its own tickets, so check whether the mail was delivered without starting a turn, and whether the idle compaction of the session (seen on its screen) matters. The cause is not proven.
