---
id: p-vxagmxx6aa
title: "Coordination events raised before ownerMachine existed stay visible to every machine: the event store envelope does not expose the mirror-ref machine"
status: wontfix
statusC: dropped
area: event-store
workType: task
created: 2026-12-21
createdBy: agent:claude-wzg5@fg-server
---

# Why

Phase 06 of plan 261221-1051-host-aware-claims gives each coordination event an owner machine written into its payload at raise. An event raised before that change has no such field, and the Event Store envelope does not tell which machine's mirror ref it was read from, so the spec's rule (owned by the mirror machine) cannot be applied; such events stay owned by every machine that reads them, as they were. They drain as they are handled, so the gap shrinks to nothing on its own, but a stale legacy event can still be counted by two supervisors until then.

# Done when

The Event Store envelope exposes the machine of the mirror ref an event was read from, Queue falls back to it for an event with no ownerMachine field, and queue.rs has an owning test: a legacy event raised on machine A is listed by A and not by B.

# Notes

Source: plan 261221-1051-host-aware-claims, closing report, named debt of phase 06.
