---
id: p-5hwg6mwj5z
title: A scheduler pulse takes one to two minutes on fg-server2, so the 60 second clock of the project is really about two minutes
status: proposed
area: scheduler
workType: task
created: 2026-12-24
createdBy: planner:fgos-6cb3@fg-server2
---

# Why

Measured on 2026-12-24 from the journal of the project's pulse unit: 198 pulses since 09:00 took a median of 114 s and at most 394 s; over three days 2,586 pulses had a median of 27.7 s and 25% ran longer than 60 s. A pulse still running holds back the next one, so presence, mailbox sync, detection and due events all run late. The pulse starts its jobs first and lists the due entries last, so the time is probably spent in due_entries (apps/fgos/src/wiring/supervision.rs) or in raising the same due entries again; that is not proved yet.

# Done when

The cause is proved with a profile of one pulse, and on fg-server2 a pulse of this project takes under 5 s at the 95th percentile over one day, with no due event lost.

# Notes

Found by the reality check of plan 261224-1547-fgosd-machine-daemon. fgosd replaces who sends the pulse, not what a pulse does, so that plan tolerates slow pulses and does not fix them.
