---
id: p-ch3ylgdvwj
title: "Trunk red is detected and owned: a trunk verifier runs after code lands, and a red GitHub CI run on main is raised instead of staying silent"
status: proposed
priority: P1
area: supervision
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-15
createdBy: agent:claude-fhao@fg-server
---

# Why

Owner decision 2026-12-15: tests leave the land door first (speed), and trunk detection follows as named work so it is not forgotten. Today nobody detects trunk red systematically: every GitHub CI run on main from 2026-12-14 17:28Z through 2026-12-15 04:43Z failed (more than 12 hours) and no component reads CI results (supervisor and watcher do not); the Windows build break was found by chance. Once the land door stops running tests under its slot, two individually green branches can make main red with no gate to catch it.

# Done when

After a land that touches code, a verifier outside the land slot runs the affected tests on the new main tip (once per batch of lands), names the landed commit and plan or branch that turned it red, and raises it to the supervisor with that owner; a failed GitHub CI run on main is raised the same way; no auto-revert (owner default A, revisit when attribution is measured).

# Notes

Follow-up of plans/reports/brainstorm-261215-1137-core-domain-responsibility-land.md (approach A: tests leave the land slot, overlap check under the slot). Owned by the coding domain; docs and marketing lands never trigger it.
