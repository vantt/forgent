---
id: p-wqd7c2tfii
title: Retire the six Work/Workflow Node imports of the human-gate door adapter
status: proposed
priority: P2
area: work-item
workType: task
goal: p-fu4fk62u5v
ceiling: execute
created: 2026-12-14
createdBy: agent:claude-czgt@fg-server
---

# Why

Plan 261030-1029-harden-gate-door-two-levels routes Work and Workflow gates through the human-gate door. Six Node files (src/intake/discovery.mjs, src/intake/plan.mjs, src/runner/iron-law-gate.mjs, src/verbs/state/read.mjs, src/workflow/case-admission.mjs, src/workflow/case-verbs.mjs) import src/native/human-gate-door.mjs directly, which fgos authority check reports as six new hexagon/order-downward edges. Node has no port-injection mechanism; adding one would be a new mechanism for code that plan 261124-1026-harden-next-round deletes in its T6 Workflow and T7 Work phases.

# Done when

None of the six files imports src/native/human-gate-door.mjs (each is deleted or ported to Rust by 261124-1026-harden-next-round T6/T7), the authority exceptions citing this row are removed, and fgos authority check --all reports no hexagon/order-downward edge to the gate door adapter.

# Notes

Owner: 261124-1026-harden-next-round#T6 (case-admission.mjs, case-verbs.mjs) and #T7 (discovery.mjs, plan.mjs, iron-law-gate.mjs, read.mjs). Created 2026-12-15 so the gate-door branch can land with named, owned exceptions.
