---
id: p-l7kytrxcjy
title: "fgos gateway start|stop|status: give any agent working in this repo a one-door way to…"
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fgos gateway start|stop|status: give any agent working in this repo a one-door way to launch/stop/check the herdr-fgos gateway (REST API + web dashboard, herdr-plugin/src/gateway.rs) as a detached background process, without hand-rolling nohup/tmux/systemd. Model the process registry (.fgos/gateway.json: pid, port, startedAt, logPath) and PID liveness check on src/runner/session.mjs's existing pattern (isPidAlive, lock-guarded registry read/write) -- new module e.g. src/runner/gateway-control.mjs. 'start' builds the release binary if missing/stale then spawns it detached (child_process.spawn, detached:true, unref, stdout/stderr to a log file) and refuses if already running; 'stop' sends SIGTERM to the recorded pid and clears the registry entry; 'status' reports pid/port/uptime/liveness plus a real curl-equivalent reachability check against /v1/contract. Register a read-only 'herdr-gateway-running' check in fgos doctor's registry (src/setup/checks.mjs) reporting current liveness -- informational only, no new config default needed since it reads the EXISTING gateway.token/port/bind from ~/.fgos/config.json, nothing new to merge into fgos setup. Also add a short mandatory doctrine line to AGENTS.md (near the existing 'Dispatch' section's own always-run-this-first convention) instructing any agent that needs the gateway/web dashboard running to run 'fgos gateway start' rather than a raw cargo run/nohup -- this is the standing instruction the user asked for after confirming MCP can't self-bootstrap the gateway it runs on (chicken-and-egg: mcp.rs's search/execute tools are mounted on the gateway's own router, so they cannot be used to start the gateway itself).

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-31v
old status: blocked
kind: feature
deps: none
refs: none
