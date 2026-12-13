---
id: p-f5g2pldoch
title: Work items whose own verify field shells 'node --test ...' directly instead of through 'npm test'…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Work items whose own verify field shells 'node --test ...' directly instead of through 'npm test' silently bypass the FGOS_DISABLE_OPPORTUNISTIC_CHECKS=1 env var that npm test's script wrapper carries (added by the already-delivered tsk-oet fix for opportunistic-check pollution). Confirmed live on tsk-67o (2026-08-24): its verify field ran node --test directly, causing spurious test failures that were only a false-negative from the missing env var, not a real regression -- fixed by editing the item's verify field to prefix FGOS_DISABLE_OPPORTUNISTIC_CHECKS=1. Any other open item whose verify field shells node --test directly (bypassing npm test) may hit the same spurious-failure class. Suggest a systemic fix: either a doctor check that flags verify fields calling node --test without that env var prefix, or documentation/convention enforcement at planning time so new items never write a bare node --test verify command.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-5lz
old status: todo
kind: bug
deps: none
refs: none
