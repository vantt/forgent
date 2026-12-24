# Phase 02: The link: keys, connections, recovery

Capability: `code:implement`. Decisions D1, D8, D9. Criteria 5 and 6 (key half).

## Inputs

- The trial report `plans/reports/session-261224-1929-machine-bridge-library-trial-iroh-vs-quinn.md`; the frame part of
  `packages/message-bus/contracts/channels.v1.json`.
- `quinn` 0.11 with only its tokio runtime and `ring` provider; `rustls` 0.23 raw public keys. Read their current documentation first.

## Files it may write

`packages/message-bus/rust/link`, `Cargo.lock`.

## Steps

1. `keys.rs`, the whole key check in one small file for the reviewer: a raw public key in both directions, TLS 1.3 only, protocol
   name `fgos-bridge/1`. A key is accepted only when the caller's current set maps it to a machine; the handshake signature is
   checked by `rustls`, never by our code. A dialer also requires the key of the machine it meant to call. The set can be replaced
   while running; a connection whose key left it is closed.
2. `connect.rs`: listen on given addresses only, dial given addresses. Per peer: its own task, handshake limit 2 s, keep-alive 5 s,
   redial at most 1 s apart. Either side's connection may be used; a second one to the same peer is harmless.
3. `ask(peer, bytes, limit)` and `tell(peer, bytes)`, one stream each. A passed limit closes the connection at once and is reported
   as `unreachable`. No resend here: the service decides.
4. Bounds on everything a stranger or a faulty peer can reach: frame size, streams at once, unfinished handshakes, bytes read
   before a peer is known.
5. The hello after the handshake: version and channel names, opaque to this crate.
6. `tests/trust.rs`: unknown key as caller and as listener, key withdrawn while connected, wrong handshake signature, right key for
   the wrong machine.
7. `tests/recovery.rs`: peer killed and started again; a UDP relay in the test that drops everything for 45 s, then lets it through.
   Both work again within 5 s, five runs each. The runs of one case are independent, so run them side by side.

## Verify

`cargo test --locked -p fgos-message-bus-link` and `fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; no other crate uses the link yet.
