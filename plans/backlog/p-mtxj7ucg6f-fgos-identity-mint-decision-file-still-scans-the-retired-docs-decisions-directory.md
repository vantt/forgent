---
id: p-mtxj7ucg6f
title: fgos identity mint decision-file still scans the retired docs/decisions/ directory
status: proposed
priority: P3
area: identity
workType: task
source:
  - plan:261021-1656-convention-second-wave
created: 2026-12-14
createdBy: planner:fgos-mtnq@fg-server
---

# Why

The decision-file sequence claim reads the NNNN- prefix of files in docs/decisions/ (packages/identity/rust/src/mint.rs:288; docs/platform/identity/spec.md section 4a), a root the documentation cutover retired and convention now forbids (retired-decisions, block). Decision files now live under docs/platform/<area>/decisions/ with mixed names (ADR-0NN-*, h-<hash>, free names), so the claim no longer sees the numbers already written, and no decision-record naming rule can be chosen until the mint and the placement agree.

# Done when

The decision-file claim reads the decision files where convention places them (or decision-file numbers are retired with a recorded decision), identity spec section 4a says the same, and the uniqueness net in test/scripts/doc-health.test.mjs covers the new location.

# Notes

Found while re-measuring plans/261021-1656-convention-second-wave on main a2368a35e (2026-12-14); that plan dropped decision-record naming because of this.
