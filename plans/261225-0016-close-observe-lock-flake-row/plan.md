---
contract: plan-v1
title: "Close the observe store-lock flake row"
lane: fast
status: draft
blockedBy: []
source:
  - p-754tnyv3e3
footprint:
  - plans/261225-0016-close-observe-lock-flake-row/**
created: 2026-12-25
---

# Close the observe store-lock flake row

## Evidence

The record door held its lock across disk syncs and a re-read of the whole shard, so a waiter could run out of its 4 s
budget. It now syncs after releasing the lock and re-reads only when a record carries its own id. Under the same load
the multiprocess tests failed 6 of 10 runs before and 0 of 10 after. The test and the timeout are unchanged.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | Record the evidence and close the row | - | `plans/261225-0016-close-observe-lock-flake-row/**` | 1 | done |
