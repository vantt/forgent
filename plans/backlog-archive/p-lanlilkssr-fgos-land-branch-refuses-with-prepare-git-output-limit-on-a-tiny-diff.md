---
id: p-lanlilkssr
title: "fgos land <branch> refuses with prepare: git-output-limit on a tiny diff"
status: wontfix
statusC: dropped
priority: P2
area: unplaced
workType: task
mergedInto: p-w5meuxhkgy
created: 2026-12-11
createdBy: agent:claude-v5dw@fg-server2
---

# Why

`fgos land <branch>` refused with `prepare: git-output-limit` about 2 minutes in, both from the main checkout and from a linked worktree, for a branch whose diff against main was only 12 lines of Cargo.lock and which was 0 commits behind main. `fgos land --paths` for the same file landed fine. The refusal does not say which git call went over the limit, and the diff size cannot explain it.

# Done when

`fgos land <branch>` prepares such a branch, or the refusal names the git call that exceeded the output limit and the limit.

# Notes

Found while landing a gateway lockfile bump on main 3e6e9ca6ae; the workaround was land --paths. Reproduce with a one-file Cargo.lock branch, 0 behind main.
