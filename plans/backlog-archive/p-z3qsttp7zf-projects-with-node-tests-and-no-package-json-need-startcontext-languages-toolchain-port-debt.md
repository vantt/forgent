---
id: p-z3qsttp7zf
title: Projects with Node tests and no package.json need startContext.languages (toolchain port debt)
status: wontfix
statusC: dropped
priority: P3
area: coding
workType: task
created: 2026-12-19
createdBy: agent:claude-wzg5@fg-server
---

# Why

The toolchain port detects languages from markers; a project with Node tests but no package.json is not detected, so the Node adapter is not chosen.

# Done when

A languageMarkers entry or explicit startContext.languages override covers it, with one owning test.

# Notes

From plan 261219-2224 closing report.
