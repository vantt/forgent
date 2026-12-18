---
id: p-6zzm6c3fxc
title: "fgos land refuses 'fast-forward main: git-timeout' on a loaded machine after a long sync"
status: done
statusC: done
priority: P1
area: git
workType: task
created: 2026-12-15
createdBy: agent:claude-demf@fg-server
---

# Why

Split from p-szbeke5db4, whose worktree-create cause is fixed (8483a13386: provisioning listed the whole ignored tree of the main checkout). Land git-timeouts are a different path: 2026-12-15 'fgos land fix/row-search-foreign-vault' answered 'fast-forward main: git-timeout; steps reached: sync 54484 ms' (main checkout behind origin, unrelated dirty tracked files), and friction records show land refusals labelled step 'prepare' after 160-2207 s (2026-12-13..15, class git-timeout, 9 records). The 'prepare' label is the catch-all of step_of in apps/fgos/src/wiring/supervision/land_refusal.rs, so these may be several causes. The catch-up door (catch_up_main_checkout_settling, packages/git/rust/src/land.rs) already asks only about paths the move writes; the slow Git command has not been identified.

# Done when

The Git command that runs out of time in a land's fast-forward and prepare refusals is identified by a trace on a loaded machine (strace -f -e execve worked for worktree create), its cost made proportional to the change rather than to the checkout, and a land refusal names the land step it actually came from instead of 'prepare'.

# Notes

Method that found the worktree-create cause: strace -f -tt -s 300 -e trace=execve on the verb, then time the killed git argv by hand.
