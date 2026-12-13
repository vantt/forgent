---
id: p-co4se3rbxp
title: "fgos land --paths with a code path always fails its gate from the main checkout: the land gate's…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos land --paths with a code path always fails its gate from the main checkout: the land gate's run-tests passed 156/156 but its store-leak guard reported '.fgos/runtime/land/<land>.log.partial' as a modification, so the land refused land-gate-failed (design-lap 2026-11-22 14:50, log .fgos/runtime/land/land-651293-1795333820509634157-2.log). The land's own gate log must live outside what run-tests watches, or be excluded from its leak check.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-7py3wsvsbs
old status: todo
kind: task
deps: none
refs: none
