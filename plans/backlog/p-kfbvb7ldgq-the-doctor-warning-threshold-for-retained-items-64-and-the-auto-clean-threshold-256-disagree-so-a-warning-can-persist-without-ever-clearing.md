---
id: p-kfbvb7ldgq
title: The doctor warning threshold for retained items (64) and the auto-clean threshold (256) disagree, so a warning can persist without ever clearing
status: proposed
priority: P3
area: supervision
workType: task
created: 2026-12-11
createdBy: agent:claude-b3fr@fg-server
---

# Why

Doctor warns when 64 items are retained, while the automatic cleanup acts only at 256, so between the two numbers the warning shows and nothing will repair it by itself. Two numbers for one condition is a second source of truth (design principle 7).

# Done when

The warning threshold and the cleanup threshold come from one config key (or the warning names the cleanup threshold and the verb that repairs it); the key is registered in core/config-standard and core/config-schema; one owning test proves the warning and the cleanup agree.

# Notes

Evidence is from the handoff of 2026-12-11; the exact item class and the two code sites were not re-read in this session, so the first step is to locate both constants and confirm the numbers. Doctor stays read-only: the repair belongs to the component's own verb (install-setup-doctor-gate).
