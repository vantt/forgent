---
id: p-qhpoiucswb
title: The worktree check of fgos git status runs several Git commands for each linked worktree
status: proposed
area: git
workType: task
discoveredFrom: p-5tprbf4be4
created: 2027-01-02
createdBy: lead:fgos-gsmf@fg-server
---

# Why

After the journal is read once, the worktree check is the part that depends least on the build profile: the Git commands a status starts used 2.9 to 4.0 s of CPU for 23 worktrees on fg-server on 2027-01-02, and the check took 0.6 to 1.8 s of wall time four at a time. A speed review found that each clean worktree still starts a HEAD resolution whose branch and tip are thrown away and up to four more Git commands.

# Done when

A profile of an installed release says what share of fgos git status the worktree check takes, and either the repeated Git commands are merged inside the existing check with the same report, measured before and after, or the row is closed because the share is small.

# Notes

Code: registration_issue, handle_in and worktree_clean_in in packages/git/rust/src/worktree.rs. Measure the release first: the live proof of the same plan gives the total.
