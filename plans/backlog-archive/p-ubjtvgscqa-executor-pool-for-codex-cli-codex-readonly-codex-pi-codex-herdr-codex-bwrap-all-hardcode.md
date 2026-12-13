---
id: p-ubjtvgscqa
title: Executor pool for codex-cli/codex-readonly/codex-pi/codex-herdr/codex-bwrap all hardcode…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Executor pool for codex-cli/codex-readonly/codex-pi/codex-herdr/codex-bwrap all hardcode CODEX_HOME=${HOME}/.codex-fgovn (confirmed in .fgos/config.json), so every concurrent session's codex dispatch shares one account's quota regardless of the codex-tetnu/codex-tetcu72 accounts that exist as shell aliases. Similarly claude/claude-reviewer executors have zero account-isolation env var (unlike codex's CODEX_HOME), so every concurrent session's claude dispatch shares one default account's session limit. Confirmed live 2026-09-15/16: real quota/session-limit walls hit twice each during code-panel-multicell-facade track execution, forcing executor swaps and dispatch retries. Fix direction: register account-rotating executor variants (or round-robin within one executor entry) for both codex and claude pools so concurrent multi-session dispatch load doesn't concentrate on one account.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-12j
old status: todo
kind: bug
deps: none
refs: none
