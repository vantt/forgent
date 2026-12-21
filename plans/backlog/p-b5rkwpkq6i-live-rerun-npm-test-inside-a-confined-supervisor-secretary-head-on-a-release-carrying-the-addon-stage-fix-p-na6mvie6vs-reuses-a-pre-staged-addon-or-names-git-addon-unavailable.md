---
id: p-b5rkwpkq6i
title: "Live rerun: npm test inside a confined supervisor/secretary head on a release carrying the addon-stage fix (p-na6mvie6vs) reuses a pre-staged addon or names git-addon-unavailable"
status: proposed
area: agent-confinement
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

The fix is proven only by a read-only stage-dir unit test; no real cage was run. The staged addon digest changes at every land, so whether heads find a fresh pre-staged addon needs a live check.

# Done when

In a live confined head, npm test -- test/scripts/check-decision-citation-drift.test.mjs runs its tests after the stage was made outside the cage, or fails with the named git-addon-unavailable cause; the result is recorded and, if stale stages are routine, an owner question on a writable in-cage stage is raised.

# Notes

Follows p-na6mvie6vs. Evidence: scripts/lib/git-addon-stage.mjs publishGitAddon.
