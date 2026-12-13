---
id: p-i6cvpny57b
title: "Hand-edit .fgos/config.json directly on main: land the real executor wiring tsk-5jl's own branch…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Hand-edit .fgos/config.json directly on main: land the real executor wiring tsk-5jl's own branch could not carry (ADR0020 -- a worker branch must never commit a change under .fgos/, per docs/how-to/fix-fgos-write-rejected-merge-block.md, precedent tsk-5ge/tsk-28o). Content already fully validated in tsk-5jl's own worktree during development (valid JSON, passes loadRunnerConfigFromDir, real live-tested): rename executors.agy -> executors.agy-cli (unchanged cli-spawn content); add new executors.agy-herdr (same agy invocation, adapter: herdr-spawn, ACTIVE); rewire capabilities.fgos-coding-implement.prefer from agy to agy-herdr (update its description); add new dormant executors.claude-herdr (adapter: herdr-spawn, liveOutput streamFlags --output-format stream-json --verbose --include-partial-messages, renderer src/runner/dispatch/live-renderers/claude-stream-json.mjs -- shipped by tsk-5jl); add new dormant executors.pi-herdr (adapter: herdr-spawn, liveOutput streamFlags empty since pi's base args already carry --mode json, renderer src/runner/dispatch/live-renderers/pi-agent-session.mjs); add new dormant executors.codex-herdr (adapter: herdr-spawn, no liveOutput -- codex's real streaming default is unverified, documented as TODO). Every dormant entry's description states it is not wired to any capability yet and how to activate (point a capability's prefer at it). Must land as a direct, single-parent commit on main, never through a worker branch -- same shape as tsk-5ge's own commit. Verify: the config stays valid JSON, passes loadRunnerConfigFromDir, and npm test stays green.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2ii
old status: blocked
kind: bug
deps: none
refs: none
