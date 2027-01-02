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
