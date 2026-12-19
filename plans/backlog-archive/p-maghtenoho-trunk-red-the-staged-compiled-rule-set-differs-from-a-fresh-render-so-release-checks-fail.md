---
id: p-maghtenoho
title: "Trunk red: the staged compiled rule set differs from a fresh render, so release checks fail"
status: wontfix
statusC: dropped
priority: P1
area: setup
workType: task
created: 2026-12-19
createdBy: supervisor:fgos-tss2@fg-server2
---

# Why

Release ticket c-2782385-1797676716542 (2026-12-19, trunk 750a00750f) failed checks-failed on one node test: test/setup/instruction-projections.test.mjs:401 (in a linked worktree the staged projection files equal a fresh render). The committed .fgos/instructions/effective/rules.json no longer matches a fresh render. Until it is fixed no release can ship, so the workflow propose fix 0804a8536f (which may lift phase 1 of 261219-0124-macos-holder-lock-driver) cannot be activated.

# Done when

A fresh render of the compiled rule set equals the committed copy on main, the node test passes, and fgos release run answers released.

# Notes

Log: .fgos/runtime/head-tickets/supervisor-forgent/c-2782385-1797676716542.log line 5160.
