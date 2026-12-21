---
id: p-sxismrpk2q
title: Worker discovery report still offers 'priority P1|P2|P3' after the order moved to value facts
status: done
statusC: done
priority: P3
area: execution
workType: task
created: 2026-12-20
createdBy: agent:claude-wzg5@fg-server
---

# Why

Plan 261220-2125 phase 05 retired P1-P3, so a worker's discovered-work report that names a priority sets a field nothing reads. The text is at packages/execution/rust/src/run_result/discovered.rs and was outside that plan's footprint.

# Done when

The discovered-work instruction offers the value facts (mission, tier, effort, risk) or none, a test pins the text, and no worker prompt names P1-P3.

# Notes

Found by the one-value-order phase 01-05 agent.
