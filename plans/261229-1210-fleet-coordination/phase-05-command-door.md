# Phase 5: the command door

Starts only when `plans/261226-1826-allocator-ledger-and-board` is done.

## Inputs
Design choices 3 to 8 of `plan.md`; discussion D7, D9, D10, D12, D20; `head_ticket.rs`;
`apps/fgos/src/wiring/head_session/start.rs` and `head-session-refusals.v1.json`; the lead admission the allocator plan
left (`free_leads` today); `head-permissions.v1.json`; `apps/fgos/src/wiring/store_host.rs`.

## Files
The footprint of row 5.

## Steps
1. The config key, read from the machine layer only, its `protectedConfigPaths` entry, and a test that a project value
   and a head's `config patch` both fail to turn it on.
2. Register the ledger in `store_host.rs` and the lock `fleet-command`; record then act; no Store or an unreadable record
   refuses the command.
3. Ticket plus `fgos internal fleet run`: check the operation against the list again, run this release's
   `fgos session start` or `session stop` with argv built from named fields, append `command-settled`, settle. A dead
   runner reads as `unknown` and is never run again.
4. Start: persona from the closed set secretary, supervisor, lead, planner, shaper, coach; name by the session name rule;
   a lead or planner only for real unfinished work (check that `session start` refuses a done plan; if not, refuse at the
   door). A lead start also needs the admission function, fail closed.
5. `fgos fleet start|stop`: command lifetime 60 s, cancel on give-up, then ask `session-host.ticket` until settled.
   `fgos fleet record`.
6. Permission rows (design choice 8) and their tests.
7. Tests: duplicate id, redelivery after a bus restart, switch off, each refusal recorded, two converted clones writing
   the ledger alternately, late delivery refused.

## Verify
`cargo test -p fgos --test fleet_command`; `cargo test -p fgos-session-host --test permissions`;
`cargo test -p fgos-fleet-coordination`; `fgos coding test run --base <branch point>`.

## Rollback
Revert the phase; queries keep working.
