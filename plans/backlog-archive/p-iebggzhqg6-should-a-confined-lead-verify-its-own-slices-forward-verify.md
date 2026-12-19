---
id: p-iebggzhqg6
title: Should a confined lead verify its own slices (forward --verify)?
status: done
statusC: done
priority: P3
area: run-supervisor
workType: task
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

OSP phase 14 never forwards --verify on a lead's run: the verify command runs as a shell outside the lead's sandbox, which the grant on q-x6m4ptz4po does not cover. Leads rely on workflow gate and phase verification instead. See plans/261125-1125-orchestration-skeleton-players/reports/lead-261218-1323-closing-report.md.

# Done when

The owner decides whether a lead may verify slices; if yes, a plan widens the grant through a decision question; if no, this row closes with the reason.

# Notes

Opened at the close of plan 261125-1125-orchestration-skeleton-players. Needs an owner decision (trust boundary).
