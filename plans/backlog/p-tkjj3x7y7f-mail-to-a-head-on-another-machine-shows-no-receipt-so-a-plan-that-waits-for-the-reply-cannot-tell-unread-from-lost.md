---
id: p-tkjj3x7y7f
title: Mail to a head on another machine shows no receipt, so a plan that waits for the reply cannot tell unread from lost
status: proposed
area: agent-mailbox
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-wybp@fg-server2
---

# Why

On fg-server2, 2026-12-23 13:33 (+07), `fgos mailbox status` reported cross-machine: 10 sent in the last 24 hours, 0 offered, 0 refused, 10 with no answer yet from the receiving machine, while the presence record of fg-server was one minute old. Plan 261222-1351 is landed and waits only for a measurement requested from fg-server at 11:06 the same day; no reply after 2.5 hours, and neither the lead nor the supervisor can tell whether the mail was read. Not established: whether the mails were never delivered or only the receipt is missing.

# Done when

A mail sent from one live machine to a live head on another is shown as offered or refused in the sender's `fgos mailbox status`, proven between two machines, and the cause of the 10 unanswered sends of 2026-12-23 is named.

# Notes

An older report of the same area is p-r4qoi7npcc (another machine pair, 2026-11-22).
