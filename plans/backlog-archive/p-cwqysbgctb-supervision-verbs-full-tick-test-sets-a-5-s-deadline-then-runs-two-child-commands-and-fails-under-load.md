---
id: p-cwqysbgctb
title: supervision_verbs full-tick test sets a 5 s deadline then runs two child commands and fails under load
status: dropped
statusC: dropped
priority: P2
area: supervision
workType: task
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

apps/fgos supervision_verbs::a_full_tick... sets a deadline 5 s ahead and then runs two `questions ask` children; at load ~100 it fails even alone (2 of 3). It is a timing bound, not a behaviour fault, and it reddens gates on a busy machine.

# Done when

The test's deadline is set relative to work the test controls (or after the children finish), and it passes 10 of 10 alone at high load.

# Notes

Found in plan:261218-1525-land-gate-failure-causes phase 1 (p-ein2j3mkf7) stress run; friction test-flake-under-load. Related: p-jsmjpfypeq.
