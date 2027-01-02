---
id: p-ro7m75gfcx
title: Live re-measure of land-gate failure causes seven days after plan 1525 landed
status: done
statusC: done
priority: P3
area: coding
workType: task
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-1525 fixed three land-gate failure causes (text file busy, mailbox_body state root, addon digest race). Its criterion 6 is only provable after a week of real verify runs on the fixed code.

# Done when

On or after 2026-12-26, rerun the plan's baseline query over verify records and friction: red-at-tests below 5 of 8, test-flake-under-load and verify-addon-digest-race counts down, or the report names what is left and why.

# Notes

Named follow-up of plan:261218-1525-land-gate-failure-causes, closing report lead-261219-0201-closing-report.md.
