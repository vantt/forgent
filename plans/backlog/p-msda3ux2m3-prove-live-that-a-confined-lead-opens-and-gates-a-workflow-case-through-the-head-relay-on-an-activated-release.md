---
id: p-msda3ux2m3
title: Prove live that a confined lead opens and gates a workflow case through the head relay on an activated release
status: proposed
priority: P2
area: run-supervisor
workType: task
dependsOn:
  - p-a3pwwllx27
goal: p-emxdvcabfq
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-pjjp@fg-server2
---

# Why

The head relay vectors prove the frames for workflow propose|status|start|gate (plan 261125-1125-orchestration-skeleton-players, phase 14), but no real confined lead has opened and gated a case through the relay on an activated release. The plan carried no live-proof criterion, so this was never tracked; its closing report names it as not proven. Related open row: p-a3pwwllx27 (a lead's workflow propose refusal is cut off).

# Done when

On an activated release that carries phase 14, a confined lead session runs workflow propose, start and gate for one case through the relay, and the case settles with its evidence recorded. Owner: run-supervisor.

# Notes

Source: closing report plans/261125-1125-orchestration-skeleton-players/reports/lead-261218-1323-closing-report.md, section Live-proof items. Needs a release newer than the one holding the phase 14 commit 2cff766ed6.
