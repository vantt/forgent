---
id: p-67622caw26
title: "Live proof: mail over the link between fg-server and fg-server2 is received in under 5 s on the activated release"
status: proposed
area: agent-mailbox
workType: task
notBefore: 2026-12-29T02:00:00Z
waitingOn: owner:supervisor
created: 2026-12-25
createdBy: agent:claude-z3j3@fg-server2
---

# Why

Criterion 11 of plans/261224-2212-message-bus-level-one can only be measured on two real machines.

# Done when

linkReceipts in fgos mailbox status --json on fg-server and fg-server2 show p99 under 5 s from sentAt to the stored answer over 100 mails.

# Notes

Needs the release activated on both, fgosd running, and the owner confirming the other machine key.
Read 2026-12-27 13:02 +07 on fg-server (fgos mailbox status --json, linkReceipts): submitted 10, answered 4, unanswered 6, no median and no p99. Not met: 100 mails are needed. fgosd runs here. fg-server2 is not measured.
Measured 2026-12-29 09:03 +07 on fg-server2 by head:supervisor-forgent, release c1709303 (fgos mailbox status --json, linkReceipts): submitted 34, answered 22, unanswered 12, median 23128 ms, no p99. Not met, and not only for lack of mails: the median alone is over four times the 5 s limit. The cause is not known; p-5cjrus36wg explains about 5 s of it at sending.
