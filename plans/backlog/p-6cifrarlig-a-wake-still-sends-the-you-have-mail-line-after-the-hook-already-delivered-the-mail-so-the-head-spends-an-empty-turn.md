---
id: p-6cifrarlig
title: A wake still sends the You have mail line after the hook already delivered the mail, so the head spends an empty turn
status: proposed
area: agent-mailbox
workType: bug
created: 2026-12-25
createdBy: secretary:fgos-ibgc@fg-server2
---

# Why

A wake mail already offered to the session by the hook is still followed by the You have mail line. The head then spends a turn on fgos mailbox inbox --claim, which answers No pending mail. Seen twice on 2026-12-25, mails 83dc7e10f84a0d84 and a54d014dc1305e15.

# Done when

A mail the hook has already delivered to a session produces no later You have mail line for it, and one test owns that behaviour.

# Notes

Details: friction class mailbox-wake-line-after-mail-already-offered. Plan 261225-1225-mailbox-delivery-latency-and-loss phase 6 edits the same line but does not fix this; its lead may say whether it fits there. Source: coordination-help raised for that plan on 2026-12-25.
