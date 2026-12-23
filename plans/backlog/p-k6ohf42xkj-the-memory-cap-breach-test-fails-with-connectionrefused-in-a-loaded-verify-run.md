---
id: p-k6ohf42xkj
title: The memory cap breach test fails with ConnectionRefused in a loaded verify run
status: proposed
area: run-supervisor
workType: task
created: 2026-12-23
createdBy: agent:claude-z3j3@fg-server2
---

# Why

controller::scope::tests::a_child_breaching_the_memory_cap_ends_while_the_scope_sibling_lives failed once in fgos coding verify and passed 3 of 3 alone.

# Done when

The cause is proven and the test passes under load without asserting less.

# Notes

Left by plan 261222-1805-approve-then-finish.
