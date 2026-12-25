# message-bus Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define the component that lets the owner's machines learn of each other's work within seconds
Design status: Accepted (settled discussion ds-tavwapf4xk)
Implementation: Partial. The channel contract, the item, the outbox, the sender's door and the delivery door exist; no process runs yet, so every send answers `not-running`, and every delivery answers `not-ready`
Canonical: Yes
Owner: message-bus component
Source: packages/message-bus/rust (crates fgos-message-bus-link, fgos-message-bus, fgos-message-bus-program)
Contracts: packages/message-bus/contracts/channels.v1.json
Provenance: First committed with the first phase of plan 261224-2212-message-bus-level-one (2026-12-25)
Writer type: Agent
Canonical for: The link between the owner's machines, the channels carried over it, the outbox, and the delivery door
Use this when: Sending something to another of the owner's machines, adding a channel, or changing what trusts a peer
Do not use this for: Mail itself (docs/platform/agent-mailbox/spec.md), machine keys and pins (docs/platform/identity/spec.md), what a notice leads to (docs/platform/supervision/spec.md), keeping the process alive (docs/platform/fgosd/spec.md)
Last reviewed: 2026-12-25
Related:
- docs/platform/agent-mailbox/spec.md
- docs/platform/identity/spec.md
- docs/platform/fgosd/spec.md
- plans/discussions/ds-tavwapf4xk-machine-bridge-and-local-bus/DISCUSSION.md
```

## 1. Purpose

Mail to another machine is there at once, a notice calls the other machine's watcher at once, and each machine knows
whether the other is up. The machines talk directly, pair by pair: fgOS runs no server, elects no leader, and no
machine forwards or keeps anything for another. If the network or `message-bus` fails, nothing is lost; everything
falls back to the pace of git.

## 2. How it differs from mail

The mailbox keeps mail: it records it, limits it, wakes an agent and settles it, and it reaches another machine
through git. `message-bus` carries a copy of a mail early and keeps nothing. The git original stays; the mailbox
recognises the second copy by the mail's id. A machine that was off gets what it missed from git, never from
`message-bus`.

## 3. Ownership boundary

### Owns
- The link between two of the owner's machines: its key, its connections and the bytes they carry.
- The channel table and the services: what is sent, delivered, merged, dropped or given back.
- The item, the outbox, and the lock that says a process accepts items.
- The process that joins the link and the services.

### Must not own
- Mail, its records, its limits and its wake (agent-mailbox).
- The machine key, the pins and who is who (identity). `message-bus` never reads the machine key.
- What a receiver does with an item. It reads the channel name and never the body.
- Truth: who holds work and whether it is done stays in git and the Event Store.
- Never carried: keys, passwords, model accounts, an answer or approval given for the owner, a change of permissions
  or configuration, code onto main, the activation of a release.

## 4. Parts

| Package | Holds | Network code |
|---|---|---|
| `fgos-message-bus-link` | keys, connections, sending bytes | yes |
| `fgos-message-bus` | channels, item, outbox, service rules, delivery | no |
| `fgos-message-bus-program` | joins the two into the process `fgos-message-bus` | yes |

The link names neither the services nor any fgOS receiver, and `fgos` links only the service crate, so no build of
`fgos` carries network code. `test/architecture.test.mjs` holds both.

## 5. Services

| Service | Promise | Level |
|---|---|---|
| cast | to every usable machine, fast, may be lost | 1 |
| call | to one machine, with an answer; unreachable is said at once | 1 (mail's "received") |
| bulk | large, resumed after a break, gives way to the others | 4, not built |

Guaranteed delivery is not a service here: it is the Event Store and the mailbox over git.

## 6. Channels

| Channel | Service | Receiver | What it does |
|---|---|---|---|
| `mail` | call, one item each | agent-mailbox | same checks as git mail, records it, answers "received" |
| `notice` | cast, merged per project directory | watcher | fetches events and runs one tick |
| `status` | cast, merged per machine and kind | identity | replaces that machine's entry in the register |

The receiver of a channel is the component that owns that kind of goods, never an agent or a person. A new channel is
a new row of the contract.

## 7. Outbox and delivery

A sender writes one file into `<main checkout>/.fgos/runtime/message-bus/outbox/` through `outbox::submit`. It needs
no socket, works the same on Linux, macOS and Windows, and is closed to a confined head, whose `.fgos/runtime` is
read-only. `submit` looks at the lock `message-bus-open` first: free means `not-running` and nothing is written. It
never waits, and a refusal changes nothing for the caller, because what it sends also travels its usual way.

The receiving process hands items to `fgos internal message-bus deliver --channel <name> --dir <project>`, run from
the project's active release: one item per line on standard input, one answer per line on standard output.

## 8. Trust

`message-bus` makes a key of its own, and identity signs it with the machine key. A peer is usable only when that
signature holds, the owner has `confirmed` the machine's pin, and the address belongs to a peer of the same Tailscale
user. A key that is not usable is refused at the handshake. The receiver takes the source machine from the key, never
from the item. A machine with no confirmed other machine opens no network port. A handshake from a host that no
usable peer's address names gets no answer and takes no handshake slot.

The private half of the bus's key is `~/.fgos/private/message-bus/key`, inside the directory every confined dispatch
sees as empty (`agent-confinement`), so a confined head cannot speak to a peer as this machine.

## 9. Limits

The contract holds them: each channel's size cap and deadline, and the frame limits. An outbox holds 500 items; over
that the oldest cast item makes room.

## 10. Failure

| What fails | What happens |
|---|---|
| no process, or no usable peer | `not-running`; nothing is written |
| the peer is off or the path is cut | the item expires at its deadline; mail arrives through git |
| the receiver cannot take the item | `not-ready`; nothing is recorded |
| a project on a release without the delivery door | git carries it until the project activates another release |

The refusal words are those of the contract.

## Lịch sử quyết định

The settled discussion `ds-tavwapf4xk` (2026-12-24) decided the direct link with no machine in the middle, one
component with a link crate that does not know the services, one receiving component per kind of goods, a key of the
bus's own signed by the machine key, and mail, notices and machine status as the first channels. A third package joins the two crates into the program, because a feature switch
would put the network code into `fgos` in every workspace build.
