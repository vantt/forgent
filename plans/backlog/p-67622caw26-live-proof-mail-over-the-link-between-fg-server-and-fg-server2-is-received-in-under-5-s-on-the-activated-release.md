---
id: p-67622caw26
title: "Live proof: mail over the link between fg-server and fg-server2 is received in under 5 s on the activated release"
status: proposed
area: agent-mailbox
workType: task
notBefore: 2026-12-26T11:56:26Z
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
