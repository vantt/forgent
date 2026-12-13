---
id: p-2uxsxemli7
title: Out-of-process dispatch worker's .fgos writes land in a disconnected store, not the canonical one
status: wontfix
statusC: dropped
priority: P3
area: unplaced
workType: task
created: 2026-12-13
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Out-of-process dispatch worker's .fgos writes land in a disconnected store, not the canonical one. Dispatched Implement step via `node src/runner/dispatch.mjs execute fgos-coding-implement --cwd <item worktree> --repo-root <main checkout>` (provider agy/cli-spawn) for tsk-ozk. Worker reported [DONE], ran 472 tests green, produced real Iron Law red/green evidence, and committed real source-code changes to the shared branch -- all genuinely correct. But its own helper script did `path.resolve('.fgos')` (bare relative path) and its 247 `topic.rename` + 1 `fgos decision` calls landed in a fully-populated but DISCONNECTED `.fgos/` inside the item's own worktree (different inode from main checkout's `.fgos`, confirmed via `stat -c '%i'` on both paths, not a symlink), never reaching the canonical store other sessions/verbs read from. `fgos return`'s own re-verify against the real store then correctly caught this as a failure (247 topics still over the length bound). Root cause suspected: the worktree the out-of-process worker operated in unexpectedly carries a real, populated `.fgos/` (contrary to the documented ADR0020 design that worktrees never carry their own `.fgos/`), and the worker's helper script resolved `.fgos` via a bare relative path instead of going through the `fgos` CLI's own `--dir`/main-checkout resolution -- so its event-log writes silently diverged from the canonical store while its git-tracked commit still looked completely successful. Full evidence and repro trail: docs/history/tsk-ozk-purpose-slug-length-fix/RESEARCH.md Round 2 (merged to main via tsk-ozk). This is a real correctness gap: an out-of-process worker can report [DONE] with a passing self-verify while never actually touching the real fgOS state store, and only an explicit cross-check against the canonical store during return/validate catches it.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-oyc
old status: todo
kind: bug
deps: none
refs: docs/history/agent-coordination-state-root/findings.md
