---
id: p-nydii5d6hz
title: ValueProjection::apply (incremental update) has no host caller, only tests
status: done
statusC: done
priority: P3
area: work-state
workType: task
created: 2026-12-20
createdBy: agent:claude-wzg5@fg-server
---

# Why

Plan 261220-2125 phase 02 shipped an incremental apply proven equal to fold, but the hosts build the projection with from_view each time. Code with no user is bigger without being better (RUL104 (better, not bigger: no new mechanism without a user)).

# Done when

Either a host uses apply where from_view is rebuilt per call and a measure shows the gain, or apply is deleted with its tests.

# Notes

Decide by measuring the order query on the real backlog first.
