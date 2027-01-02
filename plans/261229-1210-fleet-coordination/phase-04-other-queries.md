# Phase 4: the other listed questions

## Inputs
Phase 3; `apps/fgos/src/wiring/head_session/list.rs`; `apps/fgos/src/wiring/supervision.rs` (`free_leads`, plan reads);
`packages/run-supervisor/rust/src/head_ticket.rs` (`read`, `view`).

## Files
The footprint of row 4.

## Steps
1. `session-host.sessions`, `session-host.ticket`, `supervision.room`, `supervision.open-plans`: project the declared
   fields only; an unreadable fact is `unknown`. Each answers about the target project. `session-host.ticket` takes
   `--arg id=<call id>` and reads only the role `head:fleet-<the proven sender machine>`, never a role from the args; a
   runner that is gone reads `unknown`. This phase reads the ticket in the serving checkout; phase 5, which adds the
   claim, makes it follow the claim to the checkout that took the call.
1b. `config.effective`: declare it in `packages/config/contracts/fleet-operations.v1.json` with the closed list of keys
   it shows (values that say how the machine behaves, never a credential, path, address or free text), declare the
   contract in the component model, add it to the door's allow list, and answer from the target project's effective
   configuration. An unreadable value is `unknown`. Test that a secret-shaped key, a path and an undeclared key never
   appear.
2. An answer over one part is sent as `part` lines then a final one; the caller joins them in order.
3. A forwarded head reply is capped near 60 000 bytes: keep the parts on disk, let `fleet ask --reply <id> --from <n>`
   read the rest, and state the cut in the output.
4. Tests: multi-part, cancel stops the receiver, unlisted name, unknown field, wrong type, a target project not shared, a gap in `seq`, another machine's ticket.

## Verify
`cargo test -p fgos --test fleet_query`; `fgos coding test run --base <branch point>`.

## Rollback
Revert the phase.
