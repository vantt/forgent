---
id: p-zzljnwthbk
title: pre-commit rule-unit gate refuses every commit staging core/instructions/*.md on main (rule-search-unavailable, rule-unit-invalid)
status: done
statusC: done
priority: P1
area: component-authority
workType: task
parent: p-imqzfvepfo
created: 2026-12-13
createdBy: secretary:fgos-hfhq@fg-server2
---

# Why

Help event 39fa84bf8daca641: on main the gate answers rule-search-unavailable and rule-unit-invalid (pkm 36 of 37). The linked-worktree half (rule-owner-unknown) is row p-yncm5wec4t. The gate blocks the commit of plan 261213-0816-fast-lane-and-unblocking p01, whose edits sit uncommitted in its worktree.

# Done when

A commit staging core/instructions/*.md passes the gate on main and in a linked worktree; the gate has a named owner component.

# Notes

Owner: component-authority (gate owner to be named by the lead of the fast-lane plan). Sibling of p-yncm5wec4t, which stays P2 unless the owner orders otherwise; this row is P1 because it blocks the fast-lane plan. Source: supervisor event 39fa84bf8daca641 via mailbox.
