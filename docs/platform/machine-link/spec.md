# machine-link Component Specification

```txt
Document type: BA-grade area specification
Audience: Human reviewer, maintainer, implementation agent
Purpose: Define the component that connects two of the owner's machines and carries bytes between them
Design status: Accepted (split out of message-bus on the owner's word of 2026-12-28, backlog row p-jkyxkkojjl)
Implementation: Built; its one user is message-bus, whose process runs it
Canonical: Yes
Owner: machine-link component
Source: packages/machine-link/rust (crate fgos-machine-link)
Contracts: packages/machine-link/contracts/link.v1.json
Provenance: Split from the message-bus spec by plan 261229-0955-machine-link-and-message-types (2026-12-29)
Writer type: Agent
Canonical for: Link keys, connections, frames and their confirmation, and the frame limits
Use this when: Changing how two machines connect, what a connection accepts, or a frame limit
Do not use this for: What is sent and who receives it (docs/platform/message-bus/spec.md), machine keys and pins (docs/platform/identity/spec.md)
Last reviewed: 2026-12-29
Related:
- docs/platform/message-bus/spec.md
- docs/platform/identity/spec.md
```

## 1. Purpose

Two of the owner's machines talk directly: the link listens on the addresses it is given, dials the addresses it is
given, and carries one frame a stream. It knows no service, channel or receiver. A protocol is built on top of it;
today that is `message-bus`.

## 2. Ownership boundary

### Owns
- The link's key type: making it, and proving it in the handshake.
- Connections between two machines: listening, dialing, redialing, closing.
- The bytes: the hello, the frames, their confirmation and their limits.

### Must not own
- Channels, items, the outbox, delivery or what a frame means (message-bus).
- Who is a peer. The caller hands in the current set of keys and addresses; a key outside it is refused.
- Where the key is kept, the machine key and the pins (message-bus keeps the file, identity says who is who).
- A process. The link is a library; `message-bus` runs it in its one process.

`machine-link` depends on no other fgOS component, and `message-bus` depends on it. The authority check holds the
direction through the layer of each; `test/architecture.test.mjs` holds that the crate links no fgOS crate and that no
build of `fgos` links it.

## 3. Rules

- A machine of the set is named by its key. A frame's source machine comes from the key, never from the bytes.
- A key that is not in the set is refused at the handshake. A withdrawn key loses its connections.
- A handshake from a host that no address of the set names gets no answer and takes no handshake slot.
- A send is confirmed by the other side or fails: `unreachable`, `queue-full` or `too-large`. A connection with an
  overdue question is dropped and dialed again.
- The link keeps nothing: an unconfirmed frame is the caller's to send again.

## 4. Limits

`packages/machine-link/contracts/link.v1.json` holds the protocol name, the largest frame and hello, the streams of one
connection and the unfinished handshakes.

## 5. Not built

Telling two protocols apart on one listener, and long, cancellable or resumable streams, wait for a second user.

## Lịch sử quyết định

The settled discussion `ds-tavwapf4xk` (2026-12-24) built the link as a crate inside `message-bus`: `quinn`, a
connection dropped as soon as one question is overdue, and fgOS's own key check. On 2026-12-28 the owner made it the
component `machine-link`, with `message-bus` the protocol on top (backlog row `p-jkyxkkojjl`). The behaviour, the wire
protocol and the one process are unchanged.
