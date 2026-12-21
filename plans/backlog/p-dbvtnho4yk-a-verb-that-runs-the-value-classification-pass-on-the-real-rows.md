---
id: p-dbvtnho4yk
title: A verb that runs the value classification pass on the real rows
status: proposed
area: work-state
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

Phase 07 of one-value-order landed the pass (apps/fgos/src/wiring/value_classify.rs: classify, pending, coverage) over a FactSink port, proved with a fake model, but nothing calls it: no verb, no real sink onto backlog set, no read of a row's prose. The owner's host step (criterion 8) cannot run until it exists.

# Done when

A verb (for example fgos backlog classify [--backfill]) reads open non-goal rows, passes title and row prose as state data, binds the choice-model adapter through choose::adapter, writes each sure fact through the backlog set door with --fact-source decide and the answer's evidence, and prints the coverage share per fact; routes, manifest, permissions for the secretary and a changelog fragment are in place; the mod.rs dead_code allow on value_classify is removed.

# Notes

Needs routes/manifest/head-permissions (outside the phase 07 footprint). Also: the live Clef eval of the three row kinds has not been run.
