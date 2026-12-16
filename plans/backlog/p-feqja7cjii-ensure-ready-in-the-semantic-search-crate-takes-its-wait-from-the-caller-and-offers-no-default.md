---
id: p-feqja7cjii
title: ensure_ready in the semantic search crate takes its wait from the caller and offers no default
status: proposed
priority: P3
area: semantic-search
workType: task
created: 2026-12-16
createdBy: secretary:fgos-gfvs@fg-server2
---

# Why

The agent context engine keeps one 180 second bound (READY_BOUND) and the crate offers no default wait, so every other caller must invent its own bound. Found while closing plan 261210-1810-semantic-search-space and left as named debt.

# Done when

The crate owns one documented default wait for ensure_ready, callers that want the same bound use it instead of their own constant, and a test proves a caller that gives none gets the default.

# Notes

Source: plans/261210-1810-semantic-search-space/reports/integration.md, Named debt 5. Keep the one-door rule: delete the agent context engine's own constant when it moves.
