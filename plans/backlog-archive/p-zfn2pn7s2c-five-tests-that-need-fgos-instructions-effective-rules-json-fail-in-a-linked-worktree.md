---
id: p-zfn2pn7s2c
title: Five tests that need .fgos/instructions/effective/rules.json fail in a linked worktree
status: done
statusC: done
area: coding
workType: task
created: 2026-12-21
createdBy: agent:claude-oc4v@fg-server2
---

# Why

A linked worktree leaves the tracked .fgos files out of its working tree (skip-worktree), including .fgos/instructions/effective/rules.json. The start-context host reads it from the root it is given, so three tests answer 'start-rule-set-invalid: the file is not valid JSON: EOF' (run-doors-doctrine, two in project-agents) and two projection checks in instruction-projections fail. They are green on main, so fgos coding verify run in a worktree shows red that is not the branch's. The config-reading tests were fixed by reading from the main checkout; this group cannot do that blindly, because the rules a branch edits live in its own core/instructions and a main-checkout rules.json would judge stale content.

# Done when

Those five tests pass in a fresh linked worktree against the branch's own instruction sources, or are skipped there with a stated reason while the land gate keeps proving them on the candidate checkout.

# Notes

Found while closing p-wffrf4225r. Decide first whether a worktree should materialize the effective rules, or the host should compose them from the branch's core/instructions.
