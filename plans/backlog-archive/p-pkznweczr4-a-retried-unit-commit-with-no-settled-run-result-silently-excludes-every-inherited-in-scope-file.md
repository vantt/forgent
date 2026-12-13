---
id: p-pkznweczr4
title: A retried unit commit with no settled run result silently excludes every inherited in-scope file
status: done
priority: P2
area: execution-core
created: 2026-12-05
createdBy: lead:fgos-ue52@fg-server2
---

# Why

In finish_pending_commit (packages/execution/engine/src/unit_run/run.rs, commit_pins / without_pinned), a commit retried after a failed commit finds no settled runResult in history, so commit_pins is empty and every preExistingInScope path is excluded from the commit without a name. Found reviewing plan 261204-2320 phase 6, which closed the same silent exclusion in settlement but not on this retry path.

# Done when

A retried commit with no settled runResult and a non-empty preExistingInScope refuses by name (pre-existing-dirt-unrecorded with the paths) instead of committing around them; one test in packages/execution/engine/tests/unit_run.rs proves it.

# Notes

Only the path where the earlier commit already failed reaches this; a still-pending commit reuses its request.

Plan 261205-1653 (2026-12-07): landed in a6b200fdab; tests/unit_run.rs proves a retried commit with inherited files and no settled result is refused PRE_EXISTING_DIRT_UNRECORDED.
