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

message-bus only carries. Nothing owns the content and rules of what machines tell and ask each other, or the door that admits a remote query or command. Owner, 2026-12-28: the new component is named `fleet-coordination`.

# Done when

A settled and approved design says what fleet-coordination owns and does not own, where it sits against message-bus's event, query and command types, who produces and receives each, and how it uses the existing permission and ticket doors.

# Notes

Owner direction, 2026-12-28: host-surface only routes and does not carry this. Owner agreed, 2026-12-28 (replaces the earlier split the same day): message-bus owns event, query and command as its default message types, with who subscribes, fan-out, replies and per-receiver failure; on one machine an event may have many receivers, a query and a command exactly one; the store and mail keep their own items. The message-bus part of this is its own row, p-wwrnes2bub. fleet-coordination owns the concrete content (`notice`, `status`, which commands), the level, who may send, the permission rules for commands and the record of who asked; the producing component owns what its event means; watcher, identity and dashboards subscribe and use. Owner agreed two axes, 2026-12-28: the kind of an event (`notice`: something happened, go and look; `status`: how things stand now, newest only) and its level (`info`, `warning`, `error`) as a field of the item, not a kind or a channel; watcher and identity only consume; an error that needs action is written to the Store first and the bus only tells it early; add a level only when something emits it. Open points: where the producers of a kind are declared (the channel table declares one receiver per channel and no sender); how today's `notice` and `status` move under it; whether watcher and keeper are users only (advised yes); reuse of the session-host permission table and tickets; whether apps/fgos-gateway/src/remote_invocation.rs through host-runtime can be extended. Truth stays on git and the Store, never on the bus. Never over the bus: keys, approving for the owner, permissions or config, landing to main, activating a release. Prior design: discussion ds-tavwapf4xk section 3 (message-bus hands each kind of message straight to the component that owns it, which acts itself; the command door trusts the paired machine, runs an allowed command at once and records which machine sent it and who asked).
