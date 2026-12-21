---
id: p-uzydb6mpe5
title: Lock registry names the full-suite build seats, and the release stage cargo build takes a bounded job count
status: proposed
priority: P3
area: coding
workType: task
goal: p-o63guh5vrp
ceiling: execute
created: 2026-12-19
createdBy: agent:claude-aiwa@fg-server
---

# Why

Phase 8 of plan 261218-2353 added two seat lock files (full-suite-1.lock, full-suite-2.lock) next to the full-suite lock, but the full-suite row in packages/holder-lock/contracts/lock-registry.v1.json does not name them, so the registry is no longer the one source for that lock. The release stage cargo build --release --workspace still runs with all cores inside the gate seat; bounding it is a change to the shared release recipe.

# Done when

The lock-registry full-suite row names the seat files and its check passes; the release stage cargo build runs with a bounded job count through the release recipe, or the row records the measured reason not to.

# Notes

Follow-ups from the phase 8 closing report. The seat count (3) and job divisor are constants in run.rs; a config key is a separate idea for the owner.
