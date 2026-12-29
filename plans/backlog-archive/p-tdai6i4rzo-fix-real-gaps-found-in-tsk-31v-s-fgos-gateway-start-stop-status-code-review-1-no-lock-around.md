---
id: p-tdai6i4rzo
title: "fix real gaps found in tsk-31v's fgos gateway start|stop|status code review: (1) no lock around…"
status: done
statusC: done
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

fix real gaps found in tsk-31v's fgos gateway start|stop|status code review: (1) no lock around start/stop's read-check-write registry sequence -- two concurrent 'fgos gateway start' calls can both pass the not-running check before either writes, AND both share the SAME fixed .fgos/logs/gateway.log path so one invocation's startup-confirmation poll can see the OTHER invocation's process's 'listening on' line, recording the wrong pid. Fix: add a session.mjs-style PID-liveness-based lock (.fgos/gateway.lock, no TTL -- the critical section can run 60-90s during a cold cargo build, TTL would be wrong here) guarding the whole start/stop critical section, PLUS a unique per-invocation log filename (timestamp+pid) so no two starts ever share a log file even without the lock as a second independent fix. (2) gatewayStatus's fetch() to /v1/contract has no timeout -- a gateway that's alive but hung makes 'fgos gateway status' hang forever instead of reporting reachable:false quickly; add AbortSignal.timeout(). (3) minor: execFileSync's cargo build call uses the 1MB default maxBuffer, risking ENOBUFS on a verbose cold build; bump it. (4) minor: stopGateway clears the registry immediately after sending SIGTERM without confirming the process actually died, so a status call right after stop can briefly still report running:true; poll isPidAlive briefly after SIGTERM (SIGKILL as a last resort) before clearing the registry.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-2n2
old status: blocked
kind: bug
deps: none
refs: none
