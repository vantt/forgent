---
id: p-ctgrlpfnen
title: "Allocator rehearsal stage 4: watch both real machines for 24 hours on the released allocator"
status: proposed
area: supervision
workType: task
discoveredFrom: p-6l2wynngvu
notBefore: 2027-01-04T09:00:00+07:00
waitingOn: owner:supervisor
created: 2027-01-02
createdBy: lead:fgos-yotg@fg-server2
---

# Why

Stages 1 to 3 of the allocator rehearsal passed, but two real machines on the allocator release have never been seen together. Stage 3 also did not show that nothing restarted on fg-server.

# Done when

Stage 4 of plans/261226-1826-allocator-ledger-and-board/release-rehearsal.md has run on fg-server and fg-server2: a discovery, a shaping and a planning, a pause and resume with real heads, and a move of the seat. Its pass and stop conditions are judged in a report.

# Notes

Needs the owner's yes: q-yfevwdafb2 covers one discovery during stage 4, and q-afhuv22au6 forbids running stage 4. Starts only after a release that carries 53380dbda8 is active on both machines. p-7exrmgg4yg, its other condition, is done.

State on 2027-01-02 15:55. The owner gave the yes for stage 4 in the lead's chat on 2027-01-02, and both machines run the allocator. Part 1 (one discovery) passed: one discussion, ds-lcerqczisk, after three attempts. Parts 2 to 4 have not run.

- Before going on: the keeper's disk step on fg-server2 is over the 60 s stop limit (p-bzguvmlc54).
- Part 2, a shaping and a planning with a pin: held by person-waiting until the owner answers open questions. A ceiling below plan starts nothing (p-45ponmeoc5).
- Part 3, pause and resume: needs two small approved plans and full lead slots.
- Part 4, the seat moves: the owner switches watcher.enabled off on fg-server2 for over 30 minutes, then on again.
