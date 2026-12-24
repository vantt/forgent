# Phase 03: Identity: bridge key, usable peers, live register

Capability: `code:implement`. Decisions D4, D9. Criteria 3 and 6 (signature and pin half).

## Inputs

- `docs/platform/identity/spec.md` sections 5 and 5a; `signing.rs`, `pins.rs`, `shared.rs`, `presence.rs` in
  `packages/identity/rust/src`; `packages/identity/contracts/identity-event-streams.v1.json`.

## Files it may write

`packages/identity`, `docs/platform/identity/spec.md`.

## Steps

1. `bridge.rs`, signing: a record `{machine, bridgeKey, addresses, port, at}` signed through `signing::sign` under its own domain
   text `fgos-bridge-key/1\n`. Event type `identity.bridge-published` in the stream `project:identity`; the last valid one of a
   machine wins.
2. Reading: fold only that event type, check the signature with `signing::verify` (which pins an unknown key as `seen`), and keep the
   result in `<state root>/identity/bridge-peers/<machine>.json`. A record already checked under the same key is not checked again.
3. `usable_peers(state_root)`: the kept records whose pin is `confirmed` now and still has the key that signed the record. It reads
   files only, so it is cheap every 2 s. A forgotten or changed pin removes the peer.
4. `live.rs`: `<state root>/identity/live/<machine>.json` with the received time on this machine's clock, link up or down, handle, and
   the status fields as sent. An older status never replaces a newer one from the same run of the sender.
5. `fgos identity presence` shows it as one more optional field. Nothing that decides about claims reads it.
6. Tests: wrong signature, unconfirmed, withdrawn, re-keyed machine, a record naming another machine; the live register changes no
   presence verdict; a log holding the new event folds exactly as before in the session directory.

## Verify

`cargo test --locked -p fgos-identity` and `fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; the new files are ignored by every other reader.
