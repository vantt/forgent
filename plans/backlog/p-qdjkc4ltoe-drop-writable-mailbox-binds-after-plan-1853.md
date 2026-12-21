---
id: p-qdjkc4ltoe
title: "Cage drops its writable mailbox.lock and runtime/mailbox binds once plan 261124-1853 is done (agent-confinement, priority P1; source: plan 261130-0840 closing report, criterion 9 debt-ok)"
status: proposed
priority: P1
area: agent-confinement
goal: p-xhbbdcvpct
ceiling: execute
created: 2026-11-30
---

# Why

Plan 261130-0840-confined-heads-use-write-doors is done and the land door set p-fuys25q5fm to done, but its cage half is open named debt: the writable mailbox.lock and runtime/mailbox binds are still in the cage.

# Done when

After plan 261124-1853 is done, the cage no longer binds mailbox.lock or runtime/mailbox writable, and heads still send mail through the request socket.

# Notes

Evidence: plans/261130-0840-confined-heads-use-write-doors/reports/lead-261130-1410-closing.md. Opened by the secretary at a lead's request (mailbox 758d64d5f457b4e6).
