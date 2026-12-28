---
id: p-ohog7hhw7s
title: "doc-writer-door: open the cleanup row of phase 8 and retire the old record path"
status: proposed
area: session-host
workType: task
created: 2026-12-28
createdBy: agent:claude-33tl@fg-server
---

# Why

Phase 8 of plan 261127-1003-h2-step2-core-write-door moved knowledge attest and knowledge handoff to a slip the lead records (forwarder.rs stages the files, head_request.rs removes the copies). The cleanup row of step 1 was not opened because the worker was forbidden to touch the backlog.

# Done when

The remainder of step 1 that phase 8 left (the old way a writer handed in its record, and any shim or doc naming it) is removed in one change, with every caller moved, or each leftover is named with a reason.

# Notes

Source: phase-08-record-slip-and-lead-grant.md of the plan. L10: move every consumer and delete the old path in the same change.
