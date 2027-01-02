# fleet-coordination Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define the one door through which another of the owner's machines asks or orders this one
Design status: Accepted (discussion ds-j63lxb55ws-fleet-coordination, D1 to D27)
Implementation: Partly built: the listed queries are answered and `fgos fleet ask` exists; `fleet-command` is not answered yet
Canonical: Yes
Owner: fleet-coordination component
Source: packages/fleet-coordination/rust (crate fgos-fleet-coordination)
Contracts: packages/fleet-coordination/contracts/remote-operations.v1.json, packages/fleet-coordination/contracts/event-streams.v1.json, packages/config/contracts/fleet-operations.v1.json
Provenance: plans/261229-1210-fleet-coordination
Writer type: Agent
Canonical for: Which operations another machine may call, how a request is judged, and the record of the calls
Use this when: Adding a remote operation, or changing who is heard and what is recorded
Do not use this for: Channels and delivery (docs/platform/message-bus/spec.md), permission rows (docs/platform/session-host/spec.md)
Last reviewed: 2026-12-29
Related:
- docs/platform/message-bus/spec.md
- docs/platform/session-host/spec.md
```

## 1. Purpose

An agent on one of the owner's machines asks another machine a listed question, and may start or stop a head there,
through one closed, recorded door. It is code in the `fgos` program, not a process and not part of `fgosd`: each
delivery runs the receiving project's activated release, which judges the request and exits.

## 2. Ownership boundary

### Owns
- The door for queries and commands from another machine on its two channels, `fleet-query` and `fleet-command`.
- The rule of who may send, and the closed list of operations accepted from another machine.
- The record of the commands taken or refused and of the refused queries.
- Events of its own: `fleet-coordination.command-accepted`, `.command-refused`, `.command-settled` and
  `.query-refused`, folded into `fleetCalls`.

### Must not own
- The envelope, channels, delivery and filtering (message-bus).
- The names and meaning of events and operations (the component that produces or performs them).
- The link between machines (machine-link), machine keys and pins (identity).
- The permission table by role (session-host), and the Store and mail.
- Another component's query or command channel: that component brings its own checks, switch and record.

## 3. Operations

The component that performs an operation declares it in its `contracts/fleet-operations.v1.json` (name, kind, typed
fields, answer fields). A declaration alone is not callable: the name must be listed in
`contracts/remote-operations.v1.json`, and a change of that list is a change of a trust boundary. Fields are of a
closed type (id, enum, agent name); no field takes free text or a path.

### Queries

Each answers about the project whose checkout serves the call, with its declared fields only. A fact that cannot be
read, or does not have its closed shape, is `unknown`.

| Query | Answer |
|---|---|
| `distribution.running-builds` | The machine's programs and each project's activated build |
| `session-host.sessions` | Role, persona, name and state of each head session |
| `session-host.ticket` | One command ticket, read only from the asking machine's own folder; a runner that is gone reads `unknown` |
| `supervision.room` | How many more leads the machine would take for the project |
| `supervision.open-plans` | Id and status of each unfinished plan |
| `config.effective` | The effective value of each listed setting, a boolean or a number. A configuration that cannot be read makes every one `unknown` |

A reply goes in parts. `fgos fleet ask` keeps them for a day and prints as many as one output holds; `cut` names the
next part, which `fgos fleet ask --reply <id> --from <n>` reads from disk.

## 4. Judging a request

In order, each step with its own refusal word: the body is a request; the operation is declared and listed; its kind
matches the channel; the fields match exactly; the call id and the proven sender machine have their closed shapes;
the project is present; for a command, the machine's own switch is on and the call id is new (a claimed id answers
the earlier ticket and runs nothing). A remote start is never a person's override: a lead only for a `ready` or
`running` plan that an automatic start would admit now, a planner only for an unfinished plan, and a lead, planner or
shaper never past a hold. A fact that cannot be read refuses.

## 5. Record

Ledger `project:fleet-coordination`, git keeps 30 days, fold `fleetCalls`: one row for each (receiving machine,
sending machine, call id), the same whatever order the events arrive in.

## Lịch sử quyết định

- Discussion ds-j63lxb55ws: the component holds the door for remote queries and commands; message-bus holds structure
  and carriage and keeps no name list.
- The module that performs an operation declares it; the declarations are built into the release.
- The sending side uses the permission table; the receiving side judges no role, only the closed list and fields.
