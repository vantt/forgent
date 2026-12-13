---
id: p-vxyupcwqek
title: Give executors.codex-herdr a real interactiveMode path (like agy-herdr, tsk-10j precedent),…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Give executors.codex-herdr a real interactiveMode path (like agy-herdr, tsk-10j precedent), instead of leaving it dormant/dead after tsk-by0 removed herdr-spawn's plain/liveOutput mechanism. codex-herdr's own config description already flags this as unverified: whether codex exec streams live text by default or buffers is UNVERIFIED (deliberately deferred, not guessed). Scope: research whether codex exec (or a codex flag) supports a genuine interactive/TUI session compatible with herdr's agent_status-polling completion-detection scheme the way agy's -i does; if yes, implement + flip config + real live-binary proof (dispatch a real prompt, confirm real work happens, not just an idle banner -- same bar tsk-2rr's own bug proved was necessary for agy-herdr); if codex has no such mode, report that finding and this item resolves as wontfix/blocked rather than forcing a fake interactiveMode. Priority: do this first, per explicit user instruction (2026-08-27), ahead of glm and every other dormant herdr executor.

--- Premise changed 2026-09-07 (commit a12abcf3, dispatch-visibility-v0 Phase 02) ---

The agent_status-polling completion-detection scheme this item's scope is written against NO LONGER EXISTS. herdr-spawn now starts the worker with "herdr agent start <name> --kind <kind> --pane <pane>" and concludes a round from a file the worker itself wrote (outbox/result-<round>.json); agent_status is not read as completion anywhere. So the central research question -- "is codex exec compatible with herdr's agent_status-polling scheme the way agy -i is" -- is moot as written.

The work itself is NOT done: executors.codex-herdr still declares no interactiveMode, so the adapter still refuses it. But the bar is now narrower and cheaper: (1) herdr 0.8.2's own --kind list already includes "codex", so startup is a config line rather than a research question; (2) the only real unknown left is whether a codex interactive session, given a one-line pointer to brief-<round>.md, will write the ack/report/result files the brief asks for. The live-proof bar is unchanged (a real dispatch doing real work, never an idle banner -- the standard tsk-2rr's own bug established).

Re-scope this item's description before working it; do not start from the agent_status research question.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-36a
old status: todo
kind: feature
deps: none
refs: none
