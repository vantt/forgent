---
id: p-a5t3cpjiec
title: head_request test a_forwarded_raise_uses_the_project_store_and_leaves_the_worktree_snapshot_untouched fails on ubuntu CI
status: proposed
priority: P2
area: run-supervisor
created: 2026-12-04
createdBy: lead:fgos-o3ok@fg-server2
---

# Why

process-containment run 47191507438 (main 23d0475f22, 2026-12-04), containment ubuntu-latest, step Test containment drivers: the test panics at packages/run-supervisor/rust/tests/head_request.rs:2846.

# Done when

The test passes on ubuntu-latest in process-containment, or its cause is named and fixed; a local pass is not enough.

# Notes

Found by plan 261203-1922 criterion 4 (debt-ok). Not one of that plan's tests; tier 4 (261203-1159) owns head_request.rs work.
