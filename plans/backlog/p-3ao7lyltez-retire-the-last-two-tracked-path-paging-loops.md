---
id: p-3ao7lyltez
title: Retire the last two tracked-path paging loops
status: proposed
priority: P3
area: git
workType: task
goal: p-fu4fk62u5v
ceiling: execute
created: 2026-12-17
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261215-1236 moved tracked-path reads to one door, but two hand-rolled paging loops remain: the coding pack's Checkout::tracked and the host's outside_text.rs. Two copies of the same paging logic can drift from the door (design principle 1, one door).

# Done when

Both callers read tracked paths through the shared door; the two loops are deleted; their tests point at the door's owning proof.

# Notes

Named debt from plans/261215-1236-coding-pack-and-authority/reports/closing-261217-0551-coding-pack-and-authority.md (Named debt).
