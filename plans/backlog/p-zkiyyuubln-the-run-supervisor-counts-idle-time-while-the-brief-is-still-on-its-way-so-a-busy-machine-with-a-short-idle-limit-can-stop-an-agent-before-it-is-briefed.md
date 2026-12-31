---
id: p-zkiyyuubln
title: The run supervisor counts idle time while the brief is still on its way, so a busy machine with a short idle limit can stop an agent before it is briefed
status: proposed
area: run-supervisor
workType: bug
created: 2026-12-31
createdBy: agent:claude-h3l2@fg-server2
---

# Why

Seen 2026-12-31 while running tests side by side: two fake-herdr pane tests reproduced it under load with a 3 s idle limit (branch verify-side-by-side/work raised the test limit; the product behaviour is unchanged).

# Done when

The idle clock starts no earlier than the brief is delivered, proven by a test.

# Notes

Proposed owner: head:supervisor-forgent.
