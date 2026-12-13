---
id: p-uckxnq7ecg
title: Give the glm executor (currently cli-spawn/headless only, uses the claude CLI binary routed to…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Give the glm executor (currently cli-spawn/headless only, uses the claude CLI binary routed to OpenRouter's GLM 5.2 model) a real herdr-spawn interactiveMode path -- a new glm-herdr executor entry, analogous to claude-herdr but with glm's own env overrides (ANTHROPIC_BASE_URL/AUTH_TOKEN/MODEL). Since glm dispatches through the same claude binary as executors.claude-herdr, this item can reuse whatever real interactiveMode mechanism gets proven out for the Claude Code CLI's own -i-equivalent flag (shared research, not duplicated) -- if that research does not yet exist, do it here first and note it is reusable for claude-herdr too. Real live-binary proof required before considering this done, same bar as agy-herdr (tsk-10j) and codex-herdr's own item. Priority: second, right after codex-herdr, per explicit user instruction (2026-08-27) -- ahead of pi-herdr/claude-herdr and general dormant-executor cleanup.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-612
old status: todo
kind: feature
deps: none
refs: none
