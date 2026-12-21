---
id: p-uo7fhtt4lg
title: "The planner head cannot record plan defects: fgos metrics record is not in its grant, though the validating skill requires it"
status: proposed
priority: P2
area: agent-confinement
workType: task
discoveredFrom: p-hfcsr32zyt
goal: p-xhbbdcvpct
ceiling: execute
created: 2026-12-19
createdBy: planner:fgos-uibw@fg-server
---

# Why

fgos-coding-validating Step 4 tells the validator to record each plan defect with fgos metrics record (kind fgos.plan.defect.found, read by driving measure 5). A planner head that validates its own plan is refused: "metrics record is not in the grant of head:planner-... (planner) [verb-not-granted]" (2026-12-20, plan 261220-0011-head-grants-and-confinement-gaps; five defects went unrecorded and sit only in its validation report). In packages/session-host/contracts/head-permissions.v1.json only the lead and the supervisor hold a metrics record row. Widening a grant is a trust boundary and needs an answered owner question.

# Done when

Either the planner persona holds a metrics record row limited to the kind fgos.plan.defect.found (an args or input limit the forwarder enforces), with a permissions test and fgos can-i for the planner answering allow for it and deny for another kind; or the validating skill names the persona that records defects and how the planner hands them over. Skill and permission table agree.

# Notes

Found by the planner head p-hfcsr32zyt; friction signature verb-not-granted, ref backlog:p-hfcsr32zyt. Same family as the rows grouped under p-hfcsr32zyt. The metrics record row today is policy node (head relay), so a limit on the event kind is checked in the relay, not by the argv table alone.
