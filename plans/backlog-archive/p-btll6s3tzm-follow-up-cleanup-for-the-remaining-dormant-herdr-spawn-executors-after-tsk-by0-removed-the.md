---
id: p-btll6s3tzm
title: Follow-up cleanup for the remaining dormant herdr-spawn executors after tsk-by0 removed the…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Follow-up cleanup for the remaining dormant herdr-spawn executors after tsk-by0 removed the plain/liveOutput mechanism: executors.claude-herdr and executors.pi-herdr currently declare liveOutput (now dead -- herdr-spawn requires interactiveMode and throws otherwise). For each: either give it a real interactiveMode path with live-binary proof (same bar as agy-herdr/tsk-10j, codex-herdr/tsk-36a, glm-herdr/tsk-612), or delete the dead entry outright if no genuine interactive mode exists for that CLI. Also do a final repo-wide sweep for any other leftover reference to herdr-spawn's removed plain/liveOutput shape (docs, comments, other config) that tsk-by0's own removal did not already catch. Priority: lowest of the herdr-interactiveMode work -- after codex-herdr (tsk-36a) and glm-herdr (tsk-612), per explicit user instruction (2026-08-27).

--- Premise changed 2026-09-07 (commit a12abcf3, dispatch-visibility-v0 Phase 02) ---

Still accurate: executors.claude-herdr and executors.pi-herdr declare liveOutput (dead) and no interactiveMode, so herdr-spawn refuses both.

What changed is the bar this item points at. "Same bar as agy-herdr/tsk-10j" now names a mechanism that has been deleted: the pane-run startup path, the exit sentinel, and agent_status-as-completion are all gone. Giving an executor a real interactive path today means declaring interactiveMode (exitCommand, and kind when the command basename does not already name a herdr agent kind) and proving that the agent, given a one-line pointer to brief-<round>.md, writes the ack/report/result files.

The repo-wide sweep this item also asks for should now include leftover references to the REMOVED shape as well: "pane run" as a startup path, exit sentinels, and any doc or comment describing agent_status as a completion signal.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-zc3
old status: todo
kind: chore
deps: none
refs: none
