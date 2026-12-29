# Phase 4: the other listed questions

## Inputs
Phase 3; `apps/fgos/src/wiring/head_session/list.rs`; `apps/fgos/src/wiring/supervision.rs` (`free_leads`, plan reads);
`packages/run-supervisor/rust/src/head_ticket.rs` (`read`, `view`).

## Files
The footprint of row 4.

## Steps
1. `session-host.sessions`, `session-host.ticket`, `supervision.room`, `supervision.open-plans`: project the declared
   fields only; an unreadable fact is `unknown`.
2. An answer over one part is sent as `part` lines then a final one; the caller joins them in order.
3. A forwarded head reply is capped near 60 000 bytes: keep the parts on disk, let `fleet ask --reply <id> --from <n>`
   read the rest, and state the cut in the output.
4. Tests: multi-part, cancel stops the receiver, unlisted name, unknown field, wrong type, unknown project.

## Verify
`cargo test -p fgos --test fleet_query`; `fgos coding test run --base <branch point>`.

## Rollback
Revert the phase.
