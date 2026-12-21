---
id: p-yb3bs5bfdc
title: "fgOS hooks fail open in agy when the account wrapper sets HOME: the shim looks for the active release under the account home"
status: proposed
priority: P1
area: packaging-distribution
goal: p-6oeh24yhvs
ceiling: execute
created: 2026-12-05
createdBy: lead:fgos-yogf@fg-server2
---

# Why

Live probe 2026-12-05 20:40 (plans/261204-1306-agent-shell-pinned-bash/reports/live-probe-out; agy log ~/.agy-homes/tetcu72/.gemini/antigravity-cli/log/cli-20261205_203958.log): the person's agy wrapper runs agy with HOME=~/.agy-homes/<account>; every fgOS hook (delete guard, dispatch guard) then fails with 'fgos: active release entry not found: <account home>/.local/state/fgos/releases/...' and agy runs the tool call anyway, so both guards are silently off for agy in normal use. codex uses CODEX_HOME, not HOME, and its hook worked.

# Done when

An agy session started through the account wrapper (HOME set to the account home) has its fgOS PreToolUse hooks reach the activated release and judge the call, observed live; the shim's release resolution does not depend on HOME when the project's activation names the release; one test owns the behaviour.

# Notes

Error raised from packages/distribution/rust/src/shim.rs (and src/util/host-bin-path.mjs). Hook rows are project files (.agents/hooks.json); the activation is the project's .fgos/installation/activation.json. Found by the lead of plan 261204-1306-agent-shell-pinned-bash.
