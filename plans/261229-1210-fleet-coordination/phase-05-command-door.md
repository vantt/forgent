# Phase 5: the command door

## Inputs
Design choices 3 to 10 of `plan.md`; discussion D7, D9, D10, D12, D20; `head_ticket.rs`;
`apps/fgos/src/wiring/head_session/start.rs` and `head-session-refusals.v1.json`; the admission, own-list and hold functions the
allocator plan left (its phases 9 and 13); `head-permissions.v1.json`; `apps/fgos/src/wiring/store_host.rs`.

## Files
The footprint of row 5.

## Steps
1. The config key (design choice 7), its section listed in `packages/config/rust/src/bundle.rs`; a test that a project
   value does not turn it on and a `--project-only` patch of it is refused.
2. Route `fleet-command` in `message_bus.rs`, requests and replies. Check the Store (none or unreadable: `not-ready`,
   nothing claimed), then claim, record, act (design choice 6).
3. Ticket (id = call id, role `head:fleet-<sender>`) plus `fgos internal fleet run`, routed in `main.rs`: check the
   operation against the list again, run this release's `fgos session start` or `session stop` with argv built from named
   fields, append `command-settled`, settle. A dead runner reads as `unknown` and is never run again. The keeper also
   settles such a ticket `failed`/runner-gone and raises a tending failure for `head:fleet-<sender>`: keep that signal,
   and test that the query still says `unknown`.
4. Start (design choice 10): persona from the closed set secretary, supervisor, lead, planner, shaper, coach; name by the
   session name rule. Resolve the plan with the resolver `session start` uses and refuse a lead unless its status is
   `ready` or `running` (`session start` accepts `draft` and falls back to a `done` plan). Judge a planner on
   `task_of_head`: kind `plan` only, else refuse. A shaper has no plan rule. Ask the hold and, for a lead,
   the automatic-start admission immediately before starting. The allocator left no single function for
   "would an automatic start of this plan be admitted here now": make one out of the checks the automatic path runs
   (`wake::admit_ready`, `wake::ready_plan_hold`, `pull_order::commitment_hold`, the machine's own list in
   `wiring/allocator/run.rs`, holds in `wiring/allocator/holds.rs`), and have the automatic path call it too, so the rule
   stays in one place. A `running` plan is judged by what the keeper does to restart its lead.
5. `fgos fleet start|stop` (design choices 3, 4, 9): the sender check, command lifetime 30 s, wait for the reply, cancel
   on give-up, print the call id and how to read the ticket; done within 50 s, no poll loop. `fgos fleet record`. Make `session-host.ticket` follow the claim to its checkout.
6. Permission rows (design choice 9) and their tests.
7. Tests: a remote `start` and a remote `stop` that succeed, a planner name that is a discussion and one that is a row
   key, the ticket read through the other clone, a clone with no Store then one with it (the sending tests run as a supervisor head, since a verify runs under an
   agent CLI), duplicate id, redelivery after a bus restart, a failed first clone then the second (runs once), switch off,
   `draft` and `done` plan, a hold, no admission, each refusal recorded, each refused sender (lead head, plain agent
   session, worker; the owner case is a unit test in the crate with an injected process tree), two converted clones writing the ledger alternately, late delivery refused.

## Verify
Declare `fleet_command` as a `[[test]]` target in `apps/fgos/Cargo.toml`.
`cargo test -p fgos --test fleet_command`; `cargo test -p fgos-session-host --test permissions`;
`cargo test -p fgos-fleet-coordination`; `fgos coding test run --base <branch point>`.

## Rollback
Revert the phase; queries keep working.
