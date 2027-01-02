---
id: p-ofj47ikhk4
title: One identity directory for the whole cluster, kept per machine and sent over the bridge, with no git and no project scope
status: proposed
area: identity
workType: task
created: 2026-12-26
createdBy: shaper:fgos-tlie@fg-server2
---

# Why

The shared session directory and the bridge keys travel through the Event Store of a project, only because the store exists per clone. So an agent finds a session on another machine only when both machines hold the same project, against Identity's own rule 2 (identities are independent of one project), and small data that needs only its newest value takes git commits and pushes. Another machine sees id, handle, CLI, project and roles of a session, but not its long name, pane or clone. The owner settled the direction on 2026-12-26 in discussion ds-oeexio66vo, rounds 34-39: one Identity component, one directory, not durable on git.

# Done when

Each machine writes only its own part of the directory; paired machines send their part to each other over message-bus and a receiver replaces the older part; project and clone are fields of an entry, not the scope of the directory. On one paired machine, a session of another machine resolves to its handle, long name, roles, pane, project and clone id, also when the two share no project. Two machines are paired without git: they exchange keys directly over the owner's Tailscale network, the owner confirms the fingerprint once, and machines already confirmed need no new pairing. The identity.session-* and bridge-key events are no longer written to the Event Store and the old path is removed. The Identity spec says the Event Store mints the clone's store id and Identity only records it.

# Notes

Needs the owner's approval before a plan is ready: pairing opens a network port for a few minutes on a machine that has no confirmed peer, where today such a machine opens none; it takes only machines of the same Tailscale account. Paired machines will also see sessions of projects they do not hold. Machines that are not paired do not see each other's sessions. Until this lands the project:identity stream stays on git unchanged. Follow-up of discussion ds-oeexio66vo (rounds 34-39); related: p-visehu5hoy (the store), p-6l2wynngvu (which machine takes an item), p-qbrx6up64v (who holds an item).
