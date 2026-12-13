---
id: p-3azfleavi2
title: Research whether to build a new rpc/app-server dispatch adapter for codex app-server (its JSON-RPC…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Research whether to build a new rpc/app-server dispatch adapter for codex app-server (its JSON-RPC protocol, distinct from the already-wired codex exec cli-spawn executor) as an alternative/complementary way to dispatch codex through fgOS. Context already gathered this session: codex app-server is a long-lived process communicating via Content-Length-framed JSON-RPC over stdio (or a websocket/unix-socket daemon mode) -- 133 RPC methods (initialize, thread/start, turn/start, fs/*, process/spawn, mcpServer/*...), confirmed live to stay resident until the client closes stdin (clean exit 0), unlike codex exec's one-shot spawn-per-prompt model. Most notable: it supports per-command LIVE approval callbacks (ExecCommandApprovalParams/CommandExecutionRequestApprovalParams, ReviewDecision enum: approved/approved_for_session/denied/abort/timed_out) -- a fundamentally different permission model from exec's static upfront -s <policy> choice, and potentially a real path back to tsk-4kh's original goal (a live-proven permission boundary WITHOUT the bypass-all tsk-3tkc had to accept). Prior art: docs/distillery/sources/symphony.md's agent-adapter-codex-jsonrpc entry documents symphony (lineage from repository-harness) already running a codex adapter this way: initialize -> thread/start -> turn/start, 250ms event-loop polling, 30s idle reconciliation, terminal on turn/completed. src/runner/dispatch/transport.mjs's own header comment already anticipated this class of adapter (an rpc/app-server adapter... deferred until real operation shows it is needed) -- EXECUTOR_ADAPTERS today only has cli-spawn and an unused http stub; this would be a genuinely new adapter (protocol framing, multi-step handshake, mid-turn approval-callback handling), not a modification of the existing cliSpawnAdapter. The ephemeral (spawn-per-dispatch, close stdin to exit) lifecycle matches cli-spawn's 1-process-per-dispatch resource model; the daemon mode (codex app-server daemon start/stop, shared across many dispatches over time) does not and would need infra fgOS doesn't have today -- confirmed this is the right lifecycle to research first. This is research/discovery scope only -- decide whether the approval-callback path is actually reachable/buildable for fgOS's own dispatch shape, and at what cost, before any implementation commitment.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2ld
old status: todo
kind: feature
deps: none
refs: tsk-4kh, tsk-3tkc
