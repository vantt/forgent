---
contract: plan-v1
title: "The host accepts the shard compaction flag"
lane: fast
status: draft
blockedBy: []
source:
  - p-qrg5fbh4jj
footprint:
  - plans/261225-1032-fast-p-qrg5fbh4jj/**
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - test/cli/unknown-flag-rejection.test.mjs
  - changelog.d/p-qrg5fbh4jj-metrics-prune-compact.md
created: 2026-12-25
---

# The host accepts the shard compaction flag

## Outcome

`fgos metrics prune --compact` reaches its handler: a dry run reports, `--apply` folds quiet shards.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | Declare the flag | - | packages/host-runtime/contracts, test/cli | 1 | draft |
