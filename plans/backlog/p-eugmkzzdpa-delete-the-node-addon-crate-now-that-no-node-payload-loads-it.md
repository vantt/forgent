---
id: p-eugmkzzdpa
title: Delete the node-addon crate now that no Node payload loads it
status: proposed
priority: P3
area: distribution
workType: task
goal: p-fu4fk62u5v
ceiling: execute
created: 2026-12-16
createdBy: agent:claude-aiwa@fg-server
---

# Why

harden-next-round named debt: packages/execution/node-addon and its door row the-node-addon-never-links-the-execution-engine survive the Node payload deletion. Source: plans/261124-1026-harden-next-round/reports/program-close.md

# Done when

The crate and its door row are deleted, or the spec says why they stay; cargo test --workspace green.

# Notes

Opened at the close of plans/261124-1026-harden-next-round (phase 5r).
