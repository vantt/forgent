---
id: p-zmt4sl2wmt
title: fgos backlog checkpoint refuses drift-done-item-plan-running when the plan fact is done but its plan.md render still says running, so it cannot render away the drift it checks (work-item, P1)
status: done
statusC: done
priority: P1
area: work-item
workType: task
goal: p-y62qg6h6ql
ceiling: execute
created: 2026-12-19
createdBy: supervisor:fgos-vpxe@fg-server2
---

# Why

On 2026-12-19 plan 261219-1634-fast-p-7t2jdbzscj was set done through the door (fact version claude-olc4@fg-server 11:46Z) but its plan.md frontmatter still renders status: running. The checkpoint derives row p-7t2jdbzscj as done from the plan fact, then the drift check in apps/fgos/src/wiring/portfolio.rs (rule drift-done-item-plan-running) reads the stale plan.md and refuses: checkpoint-row-invalid. Every checkpoint on this checkout is refused until the render changes, and only the checkpoint writes that render.

# Done when

A plan whose fact is done renders done in the same checkpoint that derives its cited row done, and the drift check judges the facts or the renders after this checkpoint's own writes, not the stale file; a test in apps/fgos/tests/portfolio_check.rs reproduces the refusal first.

# Notes

Seen by head:supervisor-forgent on 2026-12-19 19:47 local. Refusal text: checkpoint-row-invalid: item-invalid: drift-done-item-plan-running: backlog item 'p-7t2jdbzscj' is 'done' but citing plan '261219-1634-fast-p-7t2jdbzscj' is 'running'.
