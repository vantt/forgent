---
id: p-m5r2notjov
title: "Windows: the Git Refs, Remote and Publication ports of the Node addon take a caller's lock loan"
status: proposed
priority: P3
area: git
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

On Windows the addon refuses GitRefs, GitRemote and GitPublication with git-lock-handover-unsupported: a lock the Node caller holds cannot be loaned to the port's borrowed child the way a Unix descriptor is. Anything that opens those ports from Node (the E3 bench census, the publication facade) cannot run there. The other Git ports take custody on Windows since the lock driver phase.

# Done when

On Windows the three ports borrow a lock the addon holds by its handle, as the worktree, scoped commit and sync ports do, and test/event-store/door-fixtures.test.mjs (E3 census) runs there instead of being skipped.

# Notes

Named gap 'git-loan-ports' in test/cli/helpers/windows-gaps.mjs. Raised by the windows-ci-green plan, Event Store phase; the refusal is in packages/execution/node-addon/src/git/refs.rs, remote.rs and git.rs (GitPublication).
