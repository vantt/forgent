---
id: p-vjzl72wh2s
title: D4 proof-test the named "claude" executor (runner.executors.claude, tsk-1cn) as an out-of-process…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

D4 proof-test the named "claude" executor (runner.executors.claude, tsk-1cn) as an out-of-process dispatch target: dispatch it against ../_shared/coding-worker-contract.md on a real throwaway work item via `node src/runner/dispatch.mjs execute claude --prompt ... --has-live-task-access`, and confirm GREEN/RED from real evidence -- .fgos/events.jsonl's executor.dispatch log and the throwaway item's own worktree git log -- the same D4 proof tsk-47r ran for the `pi` executor (docs/history/pi-executor-runtime-capacity/). Today claude's entry has only unit-level config-resolution proof (test/runner/dispatch.test.mjs); it has never been proven to actually satisfy coding-worker-contract.md's own boundaries (footprint discipline, cold-pickup refusal, commit-before-return) when spawned as a real out-of-process CLI worker rather than driven in-process/native. Record the round(s) in docs/history/claude-named-executor/RESEARCH.md (same feature dir tsk-1cn already created), append the real GREEN/RED finding to coding-worker-contract.md the way tsk-47r's D4 did for pi.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1jt
old status: blocked
kind: feature
deps: tsk-1cn
refs: none
