---
id: p-kmjpeyui2e
title: "Hand-off of program 261114-2051: S1 hook verdicts, Q1 and the capped-jsonl-log readers need a named owner in HARDEN next round"
status: proposed
priority: P2
area: host-surface
workType: task
created: 2026-12-12
createdBy: agent:claude-xuge@fg-server
---

# Why

Program plans/261114-2051-rust-verb-migration-program closed 2026-12-13, and its steps S1, S6b and S7 belong to plans/261124-1026-harden-next-round (draft). The owner settled this in plans/discussions/ds-wqsrwmiier-harden-next-round/DISCUSSION.md: program steps S6b and S7 are that plan's phases T6 and T7 with one owner, Workflow and Work stay separate phases and Work stays last; of S1's verdicts, the main-checkout delete guard goes to phase T2-T3 and src/state/decision-question.mjs and src/runner/hook.mjs go to phase T7. That plan's phase files do not name four things the program handed over: (1) scripts/main-checkout-delete-guard-hook.mjs (phase 1 names only src/git/main-checkout-delete-guard.mjs, and only to settle its authority); (2) Q1, whether to supersede decision 76(b) and run the delete guard and decision-question hooks natively (about 110 ms per guarded call, program plan section Q1), asked nowhere; (3) src/state/decision-question.mjs and src/runner/hook.mjs, assigned to T7 by N3 but not named in phase 5; (4) the two readers of src/observe/capped-jsonl-log.mjs (src/runner/dispatch/provider-capacity.mjs, src/observe/approve-fault-log.mjs), which the program said move with S6a and S7. Also S7's item 'restore the parity runner from history for the bridged doctor rows' is missing from phase 5's carried list. Coordination event fc3865e9520e2a35 asked the supervisor for the same.

# Done when

Each of the five items is named in the phase file of 261124-1026 that owns it (or in a sub-plan it opens), Q1 is in that phase's batched owner question, and this row is closed by that edit. If 261124-1026 is withdrawn or reshaped, the items move to its successor and this row says where.

# Notes

Source: plans/261114-2051-rust-verb-migration-program/plan.md, section Program close, Named debt and hand-offs. Also seen while closing: both invocation-fault writers keep argv index 0 (the verb as typed) verbatim, so an unknown-verb call stores its first token raw (apps/fgos/src/invocation_doors.rs record_unknown_verb; packages/observe/rust/src/invocation_fault.rs argv_shape). That is the documented shape rule, not a regression; the observe owner may decide whether an unknown verb should be shape-recorded.
