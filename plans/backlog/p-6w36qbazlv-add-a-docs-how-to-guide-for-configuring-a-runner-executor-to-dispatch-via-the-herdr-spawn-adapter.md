---
id: p-6w36qbazlv
title: Add a docs/how-to guide for configuring a runner executor to dispatch via the herdr-spawn adapter:…
status: proposed
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Add a docs/how-to guide for configuring a runner executor to dispatch via the herdr-spawn adapter: add an executors.<id> entry with invocations[].adapter set to "herdr-spawn" (reusing an existing CLI invocation shape like the claude executor), then point a capabilities.<name>.prefer at it so that capability's dispatch runs visibly inside a fresh Herdr pane instead of a captured cli-spawn subprocess. No such how-to exists yet even though the adapter itself (src/runner/dispatch/transport.mjs herdrSpawnAdapter) has been merged and tested since tsk-5x7.

--- Config surface changed 2026-09-07 (commit a12abcf3, dispatch-visibility-v0 Phase 02) ---

A how-to written against the pre-a12abcf3 shape would be wrong on the day it lands. What an executor may now declare:

- interactiveMode.kind -- which herdr agent kind to start; defaults to the command basename.
- interactiveMode.promptTimeoutMs -- refused below 10000ms, because a shorter deadline fires before herdr's own 5000ms stall detector can report the reason.
- interactiveMode.readyTimeoutMs, resendAfterMs, maxResends.
- promptDelivery (executor or invocation level) -- "file-pointer" (default: the prompt goes to brief-<round>.md and only a one-line pointer is typed) or "inline".

The guide should also say plainly what the adapter now concludes from what: a round ends when the worker's own outbox/result-<round>.json appears, never on an agent status; and a failed dispatch keeps its pane open with a named reason (agent_not_ready, agent_prompt_stalled, agent_blocked).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-1ef
old status: todo
kind: docs
deps: none
refs: none
