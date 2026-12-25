# Phase 03: Identity: bridge key, usable peers, live register

Capability: `code:implement`. Decisions D4, D9. Criteria 3 and 6 (signature and pin half).

## Inputs

- `docs/platform/identity/spec.md` sections 5 and 5a; `signing.rs`, `pins.rs`, `shared.rs`, `presence.rs` in
  `packages/identity/rust/src`; `packages/identity/contracts/identity-event-streams.v1.json`.

## Files it may write

`packages/identity`, `docs/platform/identity/spec.md`.

## Steps

1. `bridge.rs`, signing: a record `{project, machine, bridgeKey, addresses, port, at}` signed through `signing::sign` under its own domain
   text `fgos-bridge-key/1\n`. Event type `identity.bridge-published` in the stream `project:identity`; `at` is always later than
   in this machine's previous record. The newest signed `at` under the machine's present key wins, never the store's order.
2. Reading: fold only that event type, and only for *other* machines whose pin is already `confirmed`, so this reader never creates a pin and this
   machine is never its own peer. The record must name this project. Check with
   `signing::verify` and keep the result per project in `<state root>/identity/bridge-peers/<project id>/<machine>.json`. Under one key an older `at` never replaces a kept one; a record under the pinned key always replaces
   one under another key. A record already checked under the same key is not checked again.
3. `usable_peers(state_root)`: for each machine whose pin is `confirmed` now and still has the key that signed: the newest kept record, and the projects it was found in. It reads
   files only, so it is cheap every 2 s. A forgotten or changed pin removes the peer.
`missing_peers(state_root, project)` names confirmed other machines with no record in this project.
4. `live.rs`: `<state root>/identity/live/<machine>.json` with the received time on this machine's clock, link up or down, handle, and
   the status fields as sent. An older status never replaces a newer one from the same run of the sender.
5. `fgos identity presence` shows it as one more optional field. Nothing that decides about claims reads it.
6. Tests: wrong signature, unconfirmed, withdrawn, re-keyed machine, a record naming another machine, an old record published again,
   two projects holding different ages, an unknown machine leaves no pin, this machine's own record,
   a record copied from another project, a re-keyed machine whose clock went back; the live register changes no
   presence verdict; a log holding the new event folds exactly as before in the session directory.

## Verify

`cargo test --locked -p fgos-identity` and `fgos coding test run --base <branch point>`: green.

## Rollback

Revert the phase commit; the new files are ignored by every other reader.
