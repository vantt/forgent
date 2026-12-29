---
id: p-npjpgarwkb
title: "A new component `fleet-coordination`: the content and rules of what the owner's machines tell, ask and order each other"
status: todo
statusC: in-flight
area: fleet-coordination
workType: task
source:
  - discussion:ds-j63lxb55ws
created: 2026-12-28
createdBy: secretary:fgos-k35i@fg-server
---

# Why

message-bus only carries. Nothing owns the door that admits a query or a command from another machine, the rules of who may send one, or the record of what was received. Owner, 2026-12-28: the new component is named `fleet-coordination`.

# Done when

A settled and approved design says what fleet-coordination owns and does not own, where it sits against message-bus's event, query and command types, who produces and receives each, and how it uses the existing permission and ticket doors.

# Notes

The design is the discussion ds-j63lxb55ws, approved by the owner; its decision table is the authority. In short: fleet-coordination is a component (library and contract, no process) that owns the door for queries and commands on its own channels `fleet-query` and `fleet-command`, the list of operations that may be asked from another machine, who may send, and the record of received commands. It owns no event structure, channel or filter (message-bus) and no event or operation name (the module that produces or performs it declares it). Events share message-bus's channel `broadcast`; `level` is an attribute, not a kind. The first command list has two commands, start or wake an on-call agent session and stop one; a lead may only ask. The command switch is per machine and off by default.
