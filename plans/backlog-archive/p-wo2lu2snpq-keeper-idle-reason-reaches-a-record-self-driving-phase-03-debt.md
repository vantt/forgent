---
id: p-wo2lu2snpq
title: Keeper idle reason reaches a record (self-driving phase 03 debt)
status: done
statusC: done
priority: P2
area: supervision
workType: task
created: 2026-12-19
createdBy: agent:claude-wzg5@fg-server
---

# Why

Phase 03 of the self-driving plan stopped: the keeper idle reason cannot reach a record without a defaulted fn status(&self)->Option<String> on Source and an edge-triggered Decision in source_status_decisions, which touches files outside the footprint and overlaps head-grants phase 03 in supervision.rs.

# Done when

A keeper that is idle records why (parked, waiting on a question, capacity) once per change; test proves it; no per-wake spam.

# Notes

debt-ok criterion of plan 261220-0028; do after head-grants phase 03 landed (it is on main).
