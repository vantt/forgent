---
id: p-dn7fygs5ae
title: Any head can set a row's ceiling, though setting it is the owner's commitment
status: proposed
priority: P2
area: work-item
workType: task
created: 2026-12-20
createdBy: shaper:fgos-2gyg@fg-server
---

# Why

Discussion ds-3in4yb5thk settled that setting a row's ceiling is the owner's promotion of that row, and supervisor admission runs a plan only when its row has a ceiling of execute or later. Today `fgos backlog set --ceiling` is allowed to every head persona (head-permissions.v1.json allows `backlog set` to head, inherited by lead, planner and shaper) and the backlog door has no owner-only check for the ceiling fact. So any agent can commit work on the owner's behalf, and the value order (ds-sknrxghtdg) cannot rely on the ceiling meaning commitment. Who may set the ceiling is open as point 11 of ds-paus4buons (goal chain); one suggestion from ds-sknrxghtdg: inside an owner-approved active goal the supervisor may set it for the top of the advice and report it, outside goals only the owner or the secretary on the owner's word.

# Done when

Setting a ceiling is refused for every caller the settled rule of ds-paus4buons point 11 does not name, with a named refusal code, and a test proves one allowed and one refused caller.

# Notes

Found 2026-12-20 in ds-sknrxghtdg round 4 (DISCUSSION.md section 3 point 16). Contract: packages/work-item/contracts/backlog-door.v1.json (set --ceiling); permissions: packages/session-host/contracts/head-permissions.v1.json.
