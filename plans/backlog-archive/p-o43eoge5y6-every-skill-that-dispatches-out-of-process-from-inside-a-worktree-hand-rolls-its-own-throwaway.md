---
id: p-o43eoge5y6
title: Every skill that dispatches out-of-process from inside a worktree hand-rolls its own throwaway…
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Every skill that dispatches out-of-process from inside a worktree hand-rolls its own throwaway wrapper .sh file to route around the worktree-isolation guard's refusal of the compound dispatch+live-tee command, instead of using one shared, reusable helper.

Confirmed real and recurring, not hypothetical: a scratchpad sweep across 12+ past sessions (2026-08-14 through 2026-08-19) found dispatch-tsk-*.sh, run-verify*.sh, run-gate-check.sh (appearing independently in at least 3 separate sessions), poll-discover.sh, smoke-doctor.sh/smoke-handoff.sh, and similar one-off wrapper scripts scattered across scratchpad directories -- each one hand-authored inline via the session's own Write tool, following the exact same shape .agents/skills/_shared/executor-dispatch-fallback.md's Step B prescribes in prose.

Root cause already correctly diagnosed and closed by tsk-3rg and tsk-38w (both retrospective): the worktree-isolation guard is a Claude Code harness built-in, not anything in this repo's own src/ -- it cannot be patched from here, and tsk-38w's own resolution correctly stopped at documenting the wrapper-script fallback in prose rather than chasing an impossible guard fix. tsk-38w's own description already names the residual cost this item exists to close: "2 extra tool calls plus a stray file to clean up, every time this pattern... is used" across every dev-skill that dispatches out-of-process (fgos-coding-implement, fgos-coding-validating, fgos-fanout, fgos-coding-planning, fgos-coding-exploring, fgos-researching).

Goal: replace the hand-authored-every-time wrapper file with one small, reusable, tested helper (e.g. a CLI subcommand or a small script under src/runner/ or scripts/) that takes the executor id, prompt-file path, and any dispatch flags, writes the wrapper script into the current worktree, chmods it, prints the single command a session should hand to Monitor, and can also self-clean the wrapper file after the dispatch completes -- so a session calls one command instead of authoring a .sh file via Write every time. Exact shape (new CLI subcommand vs. standalone script, auto-invoke vs. print-and-let-caller-invoke, whether cleanup happens automatically or is left to the caller) is this item's own discovery/planning job to determine, not decided here.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-37l
old status: blocked
kind: bug
deps: none
refs: none
