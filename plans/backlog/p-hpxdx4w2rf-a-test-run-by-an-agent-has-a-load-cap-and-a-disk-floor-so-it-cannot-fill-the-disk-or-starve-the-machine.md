---
id: p-hpxdx4w2rf
title: A test run by an agent has a load cap and a disk floor, so it cannot fill the disk or starve the machine
status: proposed
priority: P2
area: supervision
workType: task
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-11
createdBy: agent:claude-b3fr@fg-server
---

# Why

On 2026-12-11 a full `npm test` run in a worktree filled `/` to 100% and ran at load 8-13; a later triage needed the owner to free about 20 GiB by hand, and a fresh release build of the workspace cost about 5 GiB per target directory. Nothing in the test door refuses to start or stops a run when free space or load crosses a floor; the guard had to be a hand-written watchdog.

# Done when

`node scripts/run-tests.mjs` (and the release check that calls it) refuses to start below a configured free-space floor, stops the run below a lower floor, and limits parallel jobs by load; the floors are config keys in core/config-standard; one owning test proves each refusal.

# Notes

Related but different: p-sted27obso (budget of each head's cargo directory) and p-6sd4fslxv7 (landed worktrees stay on disk). This row is the run-time guard on the test door. Reuse the existing watchdog in scripts/lib/test-file-watchdog.mjs rather than adding a second one.
