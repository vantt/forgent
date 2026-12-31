# message-bus Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define the component that lets the owner's machines learn of each other's work within seconds, and carries the Store's events between them (D-ADR0105)
Design status: Accepted (settled discussion ds-tavwapf4xk)
Implementation: Level 1 is built. The process links the machines, `fgosd` keeps it alive, the release ships and installs it, and doctor looks at it. It runs on no real machine until a release with it is activated, and the path between two real machines is not yet measured
Canonical: Yes
Owner: message-bus component
Source: packages/message-bus/rust (crates fgos-message-bus, fgos-message-bus-program)
Contracts: packages/message-bus/contracts/channels.v1.json
Provenance: First committed with the first phase of plan 261224-2212-message-bus-level-one (2026-12-25)
Writer type: Agent
Canonical for: The protocol on top of the link between the owner's machines: channels, outbox, delivery door, and which machines are peers
Use this when: Sending something to another of the owner's machines, adding a channel, or changing what trusts a peer
Do not use this for: Mail itself (docs/platform/agent-mailbox/spec.md), machine keys and pins (docs/platform/identity/spec.md), what a notice leads to (docs/platform/supervision/spec.md), keeping the process alive (docs/platform/fgosd/spec.md)
Last reviewed: 2026-12-27
Installed by: packaging-distribution (release manifest `entries.messageBus`)
Related:
- docs/platform/machine-link/spec.md
- docs/platform/agent-mailbox/spec.md
- docs/platform/identity/spec.md
- docs/platform/fgosd/spec.md
- docs/platform/store/spec.md
- plans/discussions/ds-tavwapf4xk-machine-bridge-and-local-bus/DISCUSSION.md
```

## 1. Purpose

Mail to another machine is there at once, a notice calls the other machine's watcher at once, and each machine knows
whether the other is up, and what one machine writes into the Store is readable on the other. The machines talk
directly, pair by pair: fgOS runs no server and elects no leader. `message-bus` itself forwards and keeps nothing for
another machine; the Store does hand on the events it holds (D-ADR0105 (events in the Store are the truth)). If the network or `message-bus` fails, nothing
is lost; everything falls back to the pace of git.

## 2. How it differs from mail

The mailbox keeps mail: it records it, limits it, wakes an agent and settles it, and its original reaches another
machine as a Store event, over the link or through git. `message-bus` carries a copy of a mail early and keeps
nothing; the mailbox recognises the second copy by the mail's id. A machine that was off gets a mail it missed from the
Store: from any linked machine that holds the event, or from git.

## 3. Ownership boundary

### Owns
- The channel table and the services: what is sent, delivered, merged, dropped or given back.
- The item, the outbox, and the lock that says a process accepts items.
- The process that joins the link and the services: where the link's key is kept, which keys and addresses it is
  given as peers, and the switch that closes it.

### Must not own
- Keys on the wire, connections and the bytes they carry (machine-link). `message-bus` depends on `machine-link`,
  never the reverse.
- Mail, its records, its limits and its wake (agent-mailbox).
- The machine key, the pins and who is who (identity). `message-bus` never reads the machine key.
- What a receiver does with an item. It reads the channel name and never the body.
- Truth: who holds work and whether it is done stays in git and the Store.
- Never carried as an item of the bus's own: keys, passwords, model accounts, a change of permissions or
  configuration, code onto main, the activation of a release. An owner's answer or approval travels only as a Store
  event of a shared ledger, between machines the owner confirmed (D-ADR0105 (events in the Store are the truth)).

## 4. Parts

| Package | Holds | Network code |
|---|---|---|
| `fgos-machine-link` (component `machine-link`) | keys, connections, sending bytes | yes |
| `fgos-message-bus` | channels, item, outbox, service rules, delivery | no |
| `fgos-message-bus-program` | joins the link and the services into the process `fgos-message-bus` | yes |

The link names neither the services nor any fgOS receiver, and `fgos` links only the service crate, so no build of
`fgos` carries network code. `test/architecture.test.mjs` holds both.

## 5. Services

| Service | Promise | Level |
|---|---|---|
| cast | to every usable machine or one named, fast, may be lost | 1 |
| call | to one machine, with an answer; unreachable is said at once | 1 (mail's "received", queries and commands) |
| bulk | large, resumed after a break, gives way to the others | 4, not built |

What an exchange is, is the channel's type:

| Type | Promise |
|---|---|
| `event` | it reaches every subscriber of its channel on a machine that wants its name; one subscriber's failure does not stop the others; nobody answers it |
| `query` | changes nothing; exactly one receiver on a machine and one reply |
| `command` | asks to act; exactly one receiver on a machine and one reply |

`query` and `command` are standard message types of `message-bus`: any component may open a channel of its own with
either. `fleet-query` and `fleet-command` are simply the two channels `fleet-coordination` uses. How a channel behaves
follows its row (type, flow, runs, what it is told about links), never its name.

`query` and `command` are standard message types of `message-bus`: any component may open a channel of its own with
either. `fleet-query` and `fleet-command` are simply the two channels `fleet-coordination` uses. How a channel behaves
follows its row (type, flow, runs, what it is told about links), never its name.

A channel without a type (`mail`, `store-sync`) carries another component's own goods. The `store-sync` channel copies the
Store's events between machines; it is not the type `event`.

The reply to a query or a command names one machine and may be long: any number of parts and then one final answer,
handed to the caller's directory in order and each once. The caller may cancel it, which stops the receiver there. A
query or command for a machine that is not connected when it is offered (the link lost, or never up since the bus
started) is answered `unreachable` at once and not sent, so it never runs late. For a call already sent, a
link lost for under 15 s loses nothing; lost for longer, the caller is answered `unreachable` and the other side stops.
A call not finished by its deadline ends `expired`. A part over its size, or more than 256 parts the caller's machine
has not confirmed, ends the reply (`too-large`, `queue-full`): a receiver paces itself. A machine whose bus does not
know the channel is not sent the call, and the caller is answered `unknown-channel` at once. As with every call, nothing
outlives a restart of the bus that holds it.

The bus remembers the calls it has taken only while it runs. A query or command not yet confirmed may reach the
receiver again, with the same id, after the receiving bus restarts: at-most-once is the receiver's job, by call id.

The bus remembers the calls it has taken only while it runs. A query or command not yet confirmed may reach the
receiver again, with the same id, after the receiving bus restarts: at-most-once is the receiver's job, by call id.

A call and its answer are each sent again every 2 s until the other machine's bus confirms it has them: the call until
its deadline, the answer for 60 s. Neither outlives a restart of the bus that holds it.

A sender may give a call a shorter lifetime than its channel's deadline, never a longer one. Every send of a call says
when it was made, so the receiving bus gives it only the life left: a call resent late, or waiting behind others, expires
when its sender's does (give or take the time on the link) and is then not started. One already running is stopped
then and answered `expired`, whether or not the sender's cancel arrives.

Guaranteed delivery is not a service here: it is the Store, which compares numbers over the link and keeps git as its
durable place (`docs/platform/store/spec.md`, sections 10 and 11), and the mailbox on top of it.

## 6. Channels

The list is closed and each channel states its reason. A new event name never needs a new channel.

| Channel | Service | Receiver | Why it is a channel of its own |
|---|---|---|---|
| `mail` | call, one item each | agent-mailbox: same checks as git mail, records it, answers "received" | guaranteed, acknowledged carriage with slots of its own |
| `broadcast` | cast, merged per machine, project and name | the common channel of events: every subscriber that wants the name (watcher: fetches events and runs one tick; identity: replaces the machine's entry in the register) | every event shares one delivery rule; one run per project directory, held until it begins |
| `store-sync` | cast, each | store: stores events another clone wrote and compares numbers | Store replication, paced; not the type `event` |
| `fleet-query` | call | fleet-coordination (not built: answered `not-ready`) | questions about another machine, with their own permissions and record |
| `fleet-command` | call | fleet-coordination (not built: answered `not-ready`) | requests to act, apart so neither holds up the other, with their own switch |

When the link to a peer that takes `store-sync` comes up, when that peer has restarted even if the link was never seen
down, and again each minute, the bus itself hands the store of every project shared with that peer the item
`{ kind: link, up: true }`, which asks it to compare numbers.

The receiver or subscriber of a channel is a component, never an agent or a person.

The `store-sync` channel carries every event of every ledger the Store shares with peers, not only mail or work: questions
and owner answers, approvals, supervision and the rest travel with it. It reaches only confirmed machines that have the
project (section 8). A machine that was off is served by any machine that holds the events. Its limits and the order of
projects and catch-up traffic are in the contract.

### Event names

An event's envelope has a name, a level (absent means info), a time, a source and data. The bus reads the name only,
to filter and merge, and knows no name's meaning. It keeps no list of names.

- The producer declares each name it sends in its own `contracts/bus-events.v1.json`; the receiver declares what it
  wants in `contracts/bus-subscriptions.v1.json`, and no names means every name.
- The declarations are built into the program that sends and delivers (`include_str!`). The send door refuses a name
  nobody declares (`undeclared-name`). A name this release does not know, from a newer machine, is filtered, not an
  error.
- The filter runs in the delivery door of the receiving project's activated release, not in the long-running bus,
  which may be an older build than the project's declarations. An item nobody wants is answered `done` with code
  `filtered`, which is how the bus counts it.
- An item without a name (an older bus process drops the field) goes to every subscriber.
- One channel carries all events, one delivery per directory. A delivery that has not said `began` within 20 s is
  stopped. One that has (a subscriber's tick may be long) stops holding the directory after those 20 s, so later events
  are delivered beside it, and is stopped after an hour. A stopped delivery is not done: its events wait again.

A machine that runs an older release has no `broadcast` channel: it is not sent events, and what it sends on the two
channels it used (`notice`, `status`) is answered `unknown-channel`. Until both are upgraded, a moved trunk and an
answered question reach the other machine at git's pace and by the Store's events (the `store-sync` channel is unchanged),
and the bus tells no presence; nothing is lost.

Today's names: `land.main-moved`, `questions.answered`, `identity.presence`, `message-bus.link`.

`fgos internal message-bus events [--json]` shows each name with its channel, producer and subscribers, flags a name
with no subscriber or no producer, and shows what the running bus has counted per name (sent, delivered, filtered,
failed, last time). The counts are in the bus's `status.json`, kept in memory and reset when it restarts.

## 7. Outbox and delivery

A sender writes one file into `<main checkout>/.fgos/runtime/message-bus/outbox/` through `outbox::submit`. It needs
no socket, works the same on Linux, macOS and Windows, and is closed to a confined head, whose `.fgos/runtime` is
read-only. `submit` looks at the lock `message-bus-open` first: free means `not-running` and nothing is written. It
never waits, and a refusal changes nothing for the caller, because what it sends also travels its usual way.

The receiving process hands items to `fgos internal message-bus deliver --channel <name> --dir <project>`, run from
the project's active release: one item per line on standard input, one answer per line on standard output. The receiver
of a query or a command writes a line for each part and one for the final answer, and has until the call's deadline.

## 8. Trust

`message-bus` makes a key of its own, and identity signs it with the machine key. A peer is usable only when that
signature holds, the owner has `confirmed` the machine's pin, and the address belongs to a peer of the same Tailscale
user. A key that is not usable is refused at the handshake. The receiver takes the source machine from the key, never
from the item. A machine with no confirmed other machine opens no network port. A handshake from a host that no
usable peer's address names gets no answer and takes no handshake slot.

The private half of the bus's key is `~/.fgos/private/message-bus/key`, inside the directory every confined dispatch
sees as empty (`agent-confinement`), so a confined head cannot speak to a peer as this machine.

## 9. Limits

The contract holds them: each channel's size cap and deadline. The frame limits are the link's
(`docs/platform/machine-link/spec.md`). An outbox holds 500 items; over
that the oldest cast item makes room.

## 10. Failure

| What fails | What happens |
|---|---|
| no process, or no usable peer | `not-running`; nothing is written |
| the peer is off or the path is cut | the item expires at its deadline; the Store asks again when numbers are next compared, and git carries its durable ledgers |
| the receiver cannot take the item | `not-ready`; nothing is recorded |
| a project on a release without the delivery door | git carries it until the project activates another release |

The refusal words are those of the contract.

## 11. Install, switch and health

A release ships `<release>/bin/fgos-message-bus` (`entries.messageBus`). The door that installs `fgosd` puts it beside `fgosd`,
from the same release and under the same lock. It has a digest and a record of its own
(`<fgosd state directory>/message-bus.json`), so a release that changes only the bus replaces it, and only a release
built from a newer commit than the installed bus does. A bus that does not answer its version is not installed and never
fails `fgosd`; a `fgosd` that does not come up takes its bus back with it; uninstall removes both. `fgosd` restarts the
part when its file changes (`docs/platform/fgosd/spec.md`, section 8).

`messageBus.enabled: false` closes the link; the process stays up and everything travels through git. Events of a
ledger with no git durable place then wait for the link.

The doctor row `message-bus` warns, and has no fix, when another machine is confirmed, the switch is on, and the process
is not running, finds no Tailscale, or has never reached a confirmed machine. With no confirmed other machine it passes.

## Lịch sử quyết định

Owner, 2026-12-29 (backlog row `p-wwrnes2bub`, rounds 5 to 8 of the discussion `ds-j63lxb55ws-fleet-coordination`):
a new event name never needs a new channel. The bus provides a name filter to subscribers, owns the event structure,
channels and delivery, and knows no name's meaning; names are declared by the modules that send and receive them. The
channels of `fleet-coordination` are `fleet-query` and `fleet-command`.

**Owner, 2026-12-28 and 2026-12-29 (backlog row `p-wwrnes2bub`).** `message-bus` has three types of exchange, `event`,
`query` and `command`, and long, cancellable replies are part of them, including link loss and an older machine. Who
may send, what a command does and the record of who asked stay outside (`fleet-coordination`).

**Owner, 2026-12-28 (backlog row `p-jkyxkkojjl`).** The link is a component of its own, `machine-link`, and
`message-bus` is the protocol on top. This replaces "one component with a link crate" below; the one process stays.

**D-ADR0105 (2026-12-27; `docs/platform/store/spec.md` § Lịch sử quyết định).** It replaces two statements of the
first decision below: a machine that was off no longer gets what it missed only from git, and a machine does hand on
what it holds. The Store does the handing on; the bus still keeps nothing.

The settled discussion `ds-tavwapf4xk` (2026-12-24) decided the direct link with no machine in the middle, one
component with a link crate that does not know the services, one receiving component per kind of goods, a key of the
bus's own signed by the machine key, and mail, notices and machine status as the first channels. A third package joins the two crates into the program, because a feature switch
would put the network code into `fgos` in every workspace build.

The same discussion also settled:

- The aim is to control another machine's sessions; level 1 (hearing of each other) is built first, and heavy
  freight comes much later.
- A command door, when it is built, trusts the paired machine: an allow-listed command from it runs at once. No part
  of it exists yet, and the list is approved by the owner before it is built.
- `fgosd` keeps `message-bus` alive as its first part and lends it its project list. Design, tests and code did not
  wait for `fgosd`; only switching it on did.
- "Knows at once" means the whole path, up to the other machine's first step, keeper included. `message-bus` delivers
  within seconds; making the watcher and keeper that fast is separate work, so only mail is fast end to end.
- The link is built on `quinn`, a connection is dropped as soon as one question is overdue, and fgOS therefore keeps
  its own key check, which an independent reader checks before it lands. Another library is reconsidered only if
  machines must be linked without Tailscale.
- The bus has a key of its own, signed by the machine key, and links only machines whose key the owner confirmed.
- The first round is level 1 only, three channels, machines of one Tailscale account, on Linux, macOS and Windows; git
  keeps the original of every mail.
