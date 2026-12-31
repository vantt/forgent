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

Added 2026-12-31 (owner, discussion ds-t4eq5lpzgu, rounds 2-9): the directory must also hold every identifier of an agent, let any of them lead to exactly one row, prevent duplicates and follow rotation. Read in the code that day: a session record has 32 fields, 12 of them searchable; only the handle and the role are checked for a duplicate at write, and only on one machine; a rotation makes a new record and moves the role, but no record names the session it replaced. Facts about a machine (id, alias, key, addresses, link state) sit in separate places with no lookup by name. Known faults of this class: p-dt57cqoozc (two live sessions on one pane), p-ncbcwj56cz (two sessions woken for one role), p-oor3otdl4c (a machine's short name answered unreachable).

# Done when

Each machine writes only its own part of the directory; paired machines send their part to each other over message-bus and a receiver replaces the older part; project and clone are fields of an entry, not the scope of the directory. On one paired machine, a session of another machine resolves to its handle, long name, roles, pane, project and clone id, also when the two share no project. Two machines are paired without git: they exchange keys directly over the owner's Tailscale network, the owner confirms the fingerprint once, and machines already confirmed need no new pairing. The identity.session-* and bridge-key events are no longer written to the Event Store and the old path is removed. The Identity spec says the Event Store mints the clone's store id and Identity only records it.

Also (requirements the owner agreed to put here on 2026-12-31; the design is not approved):

- One register with two tables, machines and sessions, behind one lookup door; a session row points to its one machine.
- An identifier the system gives (id, handle, role, pid, socket, pane, mailbox name) is held by at most one live session: a second registration is refused at write or replaces the first explicitly. A local one is read together with its machine. A name a person sets freely (session name, tab label) may repeat; the lookup then lists the candidates and never guesses.
- A rotation leaves a trail both ways: the new row names the session it replaces and the old row names its successor. The role always leads to the current holder, and an old id tells who replaced it.
- Every other component looks identifiers up here and keeps no copy of its own.
- A machine may have several addresses, and each of them leads to the machine. An address is a way to reach a machine, never its identity: the id and the key are.

# Notes

Needs the owner's approval before a plan is ready: pairing opens a network port for a few minutes on a machine that has no confirmed peer, where today such a machine opens none; it takes only machines of the same Tailscale account. Paired machines will also see sessions of projects they do not hold. Machines that are not paired do not see each other's sessions. Until this lands the project:identity stream stays on git unchanged. Follow-up of discussion ds-oeexio66vo (rounds 34-39); related: p-visehu5hoy (the store), p-6l2wynngvu (which machine takes an item), p-qbrx6up64v (who holds an item).

Proposals from ds-t4eq5lpzgu for the design to check, not decisions: (1) order of work: uniqueness and the rotation trail on one machine first (it causes real faults now and opens no port), then the machine table with its addresses, then the exchange between machines, the part that needs the approval above; (2) when two machines claim one Tailscale address, the one that proves its key there keeps it, and while neither can the address is not used for lookup; private LAN addresses may repeat, so candidates are listed; loopback is not recorded. Not covered by this row: the double start itself in p-ncbcwj56cz (session-host). Not known yet: how the background session in p-dt57cqoozc came by the pane id; find out before the design settles. p-oor3otdl4c goes on separately and puts the lookup of a machine by name in Identity, for this row to reuse.
