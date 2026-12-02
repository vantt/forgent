---
id: p-ijbjnmrr4v
title: "`tuple_of`, the record-to-process-tuple helper, exists in three places (one-door, priority low; needs OPC review)"
status: done
priority: P3
area: process
created: 2026-11-21
---

# Why

`apps/fgos/src/wiring/gateway_control.rs`, `packages/git/node-addon/src/process.rs:89` and a looser one in `run-supervisor` `terminal.rs:464`.

# Done when

One `facts::Record::tuple_here()` (or equivalent) in `fgos-process`; all three callers use it; a `doors` row on the body.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

Done 2026-12-02 by plan 261202-0538-tier-0-process-and-shared-leaves-one-door, landed in 94df9e36c2.
