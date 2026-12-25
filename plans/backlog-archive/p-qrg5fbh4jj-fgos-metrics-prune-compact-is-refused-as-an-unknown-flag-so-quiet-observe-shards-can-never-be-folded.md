---
id: p-qrg5fbh4jj
title: fgos metrics prune --compact is refused as an unknown flag, so quiet observe shards can never be folded
status: done
statusC: done
area: observe
workType: bug
created: 2026-12-25
createdBy: agent:claude-z3j3@fg-server2
---

# Why

The change that added shard compaction handles --compact in code but never declared the flag in the command manifest; the store holds about 39500 per-process shards that nothing can fold.

# Done when

fgos metrics prune --compact reports its dry run and --apply folds the shards, proven through the CLI.

# Notes

Found while running the compaction the owner asked for.
