---
id: p-tdd36wjq53
title: A paths land that dies after its commit or its fast-forward started still makes the same session's next paths land refuse
status: proposed
area: git
workType: bug
discoveredFrom: p-phiba5v2o4
created: 2026-12-23
createdBy: lead:fgos-i4nm@fg-server2
---

# Why

Found 2026-12-24 while fixing p-phiba5v2o4 (read in the code, not reproduced). Two leftovers of a dead paths land are not settled by the same session's retry, so it stays refused until fgos git recover runs. (1) The process dies inside its ScopedCommit after the attempt was recorded: the settle step skips the caller's own ScopedCommit and admission answers resource-recovery-required (packages/git/rust/src/scoped_commit.rs, admit_checkout). (2) The process dies after its fast-forward moved the branch and before read-tree updated the main checkout, and the remote has not moved since: the retry sees local equal to remote and returns before any catch-up (packages/land/rust/src/land.rs, fetch_and_fast_forward), then preflight refuses foreign-staged-index.

# Done when

The same session's next paths land settles both leftovers on the proof that the recorded process is dead and goes on, or refuses with a text that names the one step to run; each case has a test in the file that owns it, and a live or unknown process still refuses.

# Notes

A branch land is not expected to meet case 2, because its admission settles the chain first. An undo cut after its ref move ends like case 2.
