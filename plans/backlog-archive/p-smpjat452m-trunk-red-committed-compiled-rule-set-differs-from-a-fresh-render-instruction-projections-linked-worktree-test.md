---
id: p-smpjat452m
title: "Trunk red: committed compiled rule set differs from a fresh render (instruction-projections linked-worktree test)"
status: done
statusC: done
priority: P1
area: release
workType: task
mergedInto: p-uckp5nct43
created: 2026-12-19
createdBy: supervisor:fgos-psno@fg-server2
---

# Why

Release c-190200-1797671267758 on 2026-12-19 failed checks-failed: the node suite test 'in a linked worktree the staged projection files equal a fresh render, not the unchanging working-tree copy' (test/setup/instruction-projections.test.mjs:401) says the staged compiled rule set differs from a fresh render. No release can go out until it is green.

# Done when

A release check on main passes that test, and the compiled rule set on main equals a fresh render of core/instructions.

# Notes

Log: .fgos/runtime/head-tickets/supervisor-forgent/c-190200-1797671267758.log line 5159. Help event d308dd06707a86e7. Possibly related to the running fast plan 261219-1050-fast-p-zzljnwthbk (pre-commit rule-unit gate refuses commits staging core/instructions/*.md on main), which could explain why the regenerated file was not committed.
