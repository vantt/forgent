# fleet-coordination Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define the one door through which another of the owner's machines asks or orders this one
Design status: Accepted (discussion ds-j63lxb55ws-fleet-coordination, D1 to D27)
Implementation: Built: the listed queries and commands are answered; `fgos fleet ask`, `start`, `stop` and `record` exist; commands are off until the owner turns them on
Canonical: Yes
Owner: fleet-coordination component
Source: packages/fleet-coordination/rust (crate fgos-fleet-coordination)
Contracts: packages/fleet-coordination/contracts/remote-operations.v1.json, packages/fleet-coordination/contracts/event-streams.v1.json, packages/config/contracts/fleet-operations.v1.json
Provenance: plans/261229-1210-fleet-coordination
Writer type: Agent
Canonical for: Which operations another machine may call, how a request is judged, and the record of the calls
Use this when: Adding a remote operation, or changing who is heard and what is recorded
Do not use this for: Channels and delivery (docs/platform/message-bus/spec.md), permission rows (docs/platform/session-host/spec.md)
Last reviewed: 2027-01-02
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

`query` and `command` are message types any component may open a channel with. This door stands only before
`fleet-query` and `fleet-command`: it judges no other channel, records nothing of it, and its switch closes nothing of
it. A component that opens a command channel of its own brings, for that channel: the rule of who may send, the closed
list of what is accepted and how a request is judged, a switch the receiving machine owns, at-most-once by call id (the
bus forgets taken calls when it restarts) and a record of what was taken and refused.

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

### Commands

`session-host.start` and `session-host.stop` are the only commands. `fgos fleet start|stop <machine> --persona <p>
--name <n> [--target-project <id>]` sends one through the outbox of the target project; it never moves to another
project. It lives 30 s, so it never runs late; the verb returns within 50 s, and cancels when it gives up. A wait that
fails after the send answers `wait-failed` and cancels too. The call id is the ticket id, so the sender has it even
with no reply and reads it with `session-host.ticket`.

Only a `supervisor` or `secretary` head, or the owner at a shell (no head role, no agent session, no agent CLI above,
no agent channel), may send. The permission rows bind heads; the verb refuses every other caller itself. Every head
may ask and read the record (`fleet ask`, `fleet record` are `allow` on the base `head` rows); `fleet start|stop` are
`deny` there and `allow` for the supervisor, which the secretary inherits. A lead that needs a head on another machine
asks the supervisor with a `coordination-help` request. The receiving machine judges no role.

The receiving machine takes commands only with `fleetCoordination.commands.enabled` in its own configuration
(default off; no project file can turn it on). It then, in this order: needs a readable Store, else answers
`not-ready` so another clone can take the call; claims (sending machine, call id) under the machine state root, so
clones of a project run it once; records `command-accepted`; writes a ticket under the role `head:fleet-<sender>`; and
starts a detached runner. A call is given up for another try only while nothing is recorded: once `command-accepted`
is written the claim is kept, and a ticket that cannot be written ends the command `failed:no-ticket`. The runner checks the operation against the list again, judges a start again, runs this
release's `session start` or `session stop` with arguments built from the named fields, records `command-settled` and
settles the ticket. A taken command runs to its end. A runner that died, or that recorded itself nowhere within
60 s of the hand-off, is never run afterwards: its ticket reads `unknown`, and the keeper closes it `runner-gone` and
raises a tending failure for `head:fleet-<sender>`, and records the command settled `failed:runner-gone`. A command's ticket says it is one from its first write (its verb
is `fleet-command session start|stop`), and the hand-over, the runner taking the ticket and the keeper closing it
exclude one another, so a ticket closed as abandoned is not taken afterwards.

Claims are removed after a day, which no call outlives. Handing over a command also removes the checkout's settled
command tickets older than that, and the runners' log `.fgos/runtime/fleet/run.log` is rolled to one older file once
it passes 256 KiB.

## 4. Judging a request

In order, each step with its own refusal word: the body is a request; the operation is declared and listed; its kind
matches the channel; the fields match exactly; the call id and the proven sender machine have their closed shapes;
the project is present; for a command, the machine's own switch is on and the call id is new (a claimed id answers
the earlier ticket and runs nothing). A command past its deadline is refused `expired`, unless it was already
claimed, which is answered its ticket. A remote start is never a person's override: a lead only for a `ready` or
`running` plan that an automatic start would admit now, a planner only for an unfinished plan, and a lead, planner or
shaper never past a hold. A shaper is judged on the discussion `session start` would bind; one that names none is
refused `fact-unknown`, as `session start` would not open it either. Admission of a `ready` plan is the wake door's own admission run with every effect left out,
and it asks what the automatic take asks before it writes: the holds and the plan's claim at origin;
a `running` plan is judged by whether the keeper would restart its lead and has a seat for it. A fact that cannot be read refuses.

## 5. Record

Ledger `project:fleet-coordination`, git keeps 30 days, fold `fleetCalls`: one row for each (receiving machine,
sending machine, call id), the same whatever order the events arrive in. `fgos fleet record` prints the newest 50.

## Lịch sử quyết định

- Discussion ds-j63lxb55ws: the component holds the door for remote queries and commands; message-bus holds structure
  and carriage and keeps no name list.
- The module that performs an operation declares it; the declarations are built into the release.
- The sending side uses the permission table; the receiving side judges no role, only the closed list and fields.
