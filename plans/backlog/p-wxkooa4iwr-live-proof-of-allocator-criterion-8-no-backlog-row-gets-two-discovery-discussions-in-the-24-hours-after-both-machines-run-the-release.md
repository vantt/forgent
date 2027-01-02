---
id: p-wxkooa4iwr
title: "Live proof of allocator criterion 8: no backlog row gets two discovery discussions in the 24 hours after both machines run the release"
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

Criterion 8 of plan 261226-1826 can only be shown on the activated release. Before the allocator, 26 of 146 rows had two discovery discussions, because a discovery start took no claim on origin.

# Done when

Counted from plans/discussions/*/DISCUSSION.md on origin over the 24 hours after the release that carries 53380dbda8 is active on both fg-server and fg-server2: no row has two discovery discussions opened in that window. The count, the window and the release are written down.

# Notes

Start instant: 24 hours after the later of the two activations; the date on this row is an estimate, move it when the release is activated. Owner: supervisor. Needs at least one discovery started in the window, else the answer is not shown. See plans/261226-1826-allocator-ledger-and-board/plan.md, criterion 8.
