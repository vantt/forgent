---
id: p-wkbwlsmwl6
title: Register claude as a named executor in .fgos/config.json's runner.executors, mirroring the…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Register claude as a named executor in .fgos/config.json's runner.executors, mirroring the agy/codex entries, instead of relying only on the top-level runner.executor default. Today runner.executor (top-level, unnamed) is the fallback default for claude dispatch, but claude has no runner.executors.claude entry the way agy and codex now do -- inconsistent mechanism for the same provider class. Add a real runner.executors.claude entry (kind, invocations, any providerModel/rigorOverrides it needs) so claude is addressable and configurable the same way agy/codex are, increasing dispatch capacity/consistency.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1cn
old status: blocked
kind: feature
deps: none
refs: none
