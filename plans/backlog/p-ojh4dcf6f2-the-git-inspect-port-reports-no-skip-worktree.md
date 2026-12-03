---
id: p-ojh4dcf6f2
title: The Git Inspect port reports no skip-worktree flag, so an effective-instruction-set write onto a skip-worktree path cannot refuse
status: done
priority: P2
area: git
created: 2026-11-21
---

# Why

`trackedPaths` is plain `ls-files --cached`; `src/setup/instruction-projections.mjs` therefore writes `.fgos/instructions/effective/repo.json` (skip-worktree in every linked worktree) without knowing. `fgos worktree remove` now accepts the byte-identical write-back, so nothing strands, but a differing write is invisible at the writer. No port verb was added (a new capability, outside hardening). OPC decides whether the port should carry the flag.

# Done when

The Inspect port lists the skip-worktree flag per tracked path, and the projection writer refuses a skip-worktree target whose bytes differ from the index; or OPC records that the remove-side check is enough and closes this.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done by plan 261203-0800-tier-2-git-terminal-rotation-one-door phase 4, landed at e6cbeb382e (2026-12-03).

Closed on the remove-side check plus Inspect reporting skip-worktree; the writer-side refusal for the real skip-worktree target (.fgos/instructions/effective/rules.json, written by the Rust context engine) is not done and is named debt in the plan closing report.
