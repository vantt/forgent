---
id: p-npjpgarwkb
title: "A new component `fleet-coordination`: know, see and act across the owner's machines (event, query, command over message-bus)"
status: proposed
area: fleet-coordination
workType: task
created: 2026-12-28
createdBy: secretary:fgos-k35i@fg-server
---

# Why

message-bus only carries. Nothing owns what an event, a query or a command between machines is, or the door that admits a remote query or command. Owner, 2026-12-28: the new component is named `fleet-coordination`.

# Done when

A settled and approved design says what fleet-coordination owns and does not own, the meaning of event, query and command, who produces and receives each, and how it uses the existing permission and ticket doors.

# Notes

Owner direction, 2026-12-28: host-surface only routes and does not carry this. Owner agreed the split, 2026-12-28: fleet-coordination owns what event, query and command are, the list of kinds and the shape of the item; the producing component owns what its event means; the receiving component decides what to do with it; message-bus only carries. Owner agreed two axes, 2026-12-28: the kind of an event (`notice`: something happened, go and look; `status`: how things stand now, newest only) and its level (`info`, `warning`, `error`) as a field of the item, not a kind or a channel; watcher and identity only consume; an error that needs action is written to the Store first and the bus only tells it early; add a level only when something emits it. Open points: where the producers of a kind are declared (the channel table declares one receiver per channel and no sender); how today's `notice` and `status` move under it; whether watcher and keeper are users only (advised yes); reuse of the session-host permission table and tickets; whether apps/fgos-gateway/src/remote_invocation.rs through host-runtime can be extended. Truth stays on git and the Store, never on the bus. Never over the bus: keys, approving for the owner, permissions or config, landing to main, activating a release. Prior design: discussion ds-tavwapf4xk section 3 and D4, D5.
