---
id: p-3y4wu5fmbw
title: startContext.languages description says to set it for a project with Node tests and no package.json
status: proposed
priority: P3
area: config
workType: task
goal: p-n536gu4to3
ceiling: execute
created: 2026-12-20
createdBy: agent:claude-wzg5@fg-server
---

# Why

A project with Node tests but no package.json is not detected as Node, so the Node toolchain adapter is not chosen. The override startContext.languages already exists and is tested, but its description does not tell a user this is the case to set it for (found closing p-z3qsttp7zf).

# Done when

The description of languages in core/config-schema/startContext.schema.yaml carries one sentence naming that case, the rendered config docs are regenerated, and the config checks pass.

# Notes

One-hunk row, used as the live proof of plan 261219-2354-fast-lane-hardening criterion 7 (p-blfp65bwfp).
