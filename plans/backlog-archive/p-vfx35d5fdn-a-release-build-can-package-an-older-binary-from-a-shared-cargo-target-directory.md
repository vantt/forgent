---
id: p-vfx35d5fdn
title: A release build can package an older binary from a shared cargo target directory
status: done
statusC: done
area: packaging-distribution
workType: task
created: 2026-12-24
createdBy: agent:claude-z3j3@fg-server2
---

# Why

On a second machine the build reported success and activation Ready while the staged binary lacked a verb the checkout had.

# Done when

The build proves the staged binary matches the source revision, or builds in its own target directory.

# Notes

From plans/261223-1413-rule-homes-and-workflow-entry-point/reports/closing-report.md
