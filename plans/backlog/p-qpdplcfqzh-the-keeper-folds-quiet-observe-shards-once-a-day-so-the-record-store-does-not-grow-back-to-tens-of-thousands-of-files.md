---
id: p-qpdplcfqzh
title: The keeper folds quiet observe shards once a day, so the record store does not grow back to tens of thousands of files
status: proposed
area: observe
workType: task
created: 2026-12-25
createdBy: agent:claude-z3j3@fg-server2
---

# Why

Every fgos process without a session leaves its own shard; folding them with fgos metrics prune --compact --apply happens only when somebody remembers to run it. On 2026-12-25 the store of this repository held about 39500 record shards before one manual run.

# Done when

On its own runs the keeper folds observe shards unchanged for 24 hours at most once a day in each project, without an owner or head action, and reports what it folded; a held observe lock leaves the files as they are.

# Notes

Owner asked for this row. Reuse the existing compaction (packages/observe record store compact) rather than a second fold. Depends on the flag being accepted (p-qrg5fbh4jj).
