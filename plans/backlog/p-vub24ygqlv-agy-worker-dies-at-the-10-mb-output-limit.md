---
id: p-vub24ygqlv
title: "An agy worker dies when its output reaches the 10 MB limit and the Unit fails without a usable result (execution, P1; source: owner order, 2026-11-30)"
status: proposed
priority: P1
area: execution
created: 2026-11-30
---

# Why

An agy worker whose output reaches the 10 MB limit dies, and the Unit fails with no usable result or clear cause, wasting the whole run.

# Done when

An agy worker no longer dies at the 10 MB output limit (the output is bounded or drained so the worker keeps running), or the Unit fails with the limit named as the cause; a test proves the large-output path.

# Notes

Opened by the secretary on the owner's order, 2026-11-30. The shaper or lead gathers the concrete evidence (run id, log) before planning.
