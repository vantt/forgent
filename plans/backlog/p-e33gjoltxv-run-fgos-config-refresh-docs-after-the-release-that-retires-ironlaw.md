---
id: p-e33gjoltxv
title: Run fgos config refresh-docs after the release that retires ironLaw
status: proposed
priority: P3
area: config
workType: task
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-1217 dropped two riskPaths doc lines from .fgos/config.yaml because of release-window drift; the installed release still documents the retired keys.

# Done when

Once a release carrying bf94bbff0a is installed, fgos config refresh-docs restores the riskPaths doc lines and the release CI external-consumer upgrade proof passes on checkpoint.fallbackIntervalSec.

# Notes

Source: plans/261218-1217-iron-law-refusal-from-facts/reports/lead-261218-1705-closing-report.md, follow-ups 2 and 3.
