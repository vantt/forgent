---
id: p-n3vhv4psyw
title: plain `fgos doc locate|check` in a linked worktree is refused with '.fgos/ not found' although the same release binary and the dev host run it there
status: proposed
area: documentation
workType: task
ceiling: execute
created: 2026-12-29
createdBy: agent:claude-33tl@fg-server
---

# Why

Phase 14 step 1 of the doc-writer-door plan (live check before the door is turned on) found on 2026-12-29 that, with the release sourced from 16c8697cf9 activated, `fgos doc check --all` and `fgos doc locate --json --intend none --draft x` run from a linked worktree via the launcher /home/vantt/.local/bin/fgos fail: 'fgos: .fgos/ not found at <worktree>/.fgos -- ... worktrees never carry .fgos/' (the message cites ADR0020 (a worker worktree never carries the .fgos/ directory)). The same call passes with `--dir <main checkout>`, when the release's own bin/fgos is called directly from the worktree, and with a host built from the branch (npm run fgos:dev). `fgos backlog show` passes through the launcher in the same worktree. Phase 9 of the plan says locate resolves the main checkout from a linked worktree, and every head works in a linked worktree, so turning the door on (a hook and a procedure that tell agents to run these verbs) would refuse them all.

# Done when

Through the launcher, from a linked worktree and from a head's cage, `fgos doc locate`, `doc ticket` and `doc check` answer as they do from the main checkout; one test owns it at the lowest layer that sees the refusal (store admission or the launcher hand-over); phase 14 step 1 is re-run on the activated release and passes.

# Notes

Cause not yet found. Facts: no change to store_admission.rs or the doc wiring between 16c8697cf9 and main. The launcher prints 'fgos: using project <main>' and the host then refuses at the worktree dir; the direct release binary prints no such line and works. Blocks phase 14 and phase 6 of plans/261127-1003-h2-step2-core-write-door.
