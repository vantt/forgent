# Phase 3: ask a machine what it runs

## Inputs
Phases 1 and 2; discussion D15 to D19; `apps/fgos/src/wiring/message_bus.rs` and `message_bus/send.rs`;
`packages/fgosd/rust/src/files.rs` (project list, installed records);
`packages/host-runtime/rust/src/activation.rs`; `packages/identity/rust/src/bridge.rs` (`usable_peers`).

## Files
The footprint of row 3.

## Steps
1. Route `deliver` of `fleet-query` to `wiring/fleet`: a body with `answer` is a reply (design choice 2), else a request.
   Refuse the fleet channels when the process carries a head or session identity.
2. Answer `distribution.running-builds` from the real files at question time (D19); where only the installed version is
   known, say installed. Project the declared fields only, never a path.
3. `fgos fleet ask <machine> <query>`: pick a project shared with the machine (current one first; only projects whose
   activation is the running release), submit, wait on `<main>/.fgos/runtime/fleet/replies/<id>/`, default 30 s, at most
   50 s from a head, cancel on give-up. On `unknown-channel` or `not-ready` try the next shared project, then answer
   `not-supported` (D17). Only queries retry.
4. Manifest and route rows, `effect: read`. Print remote text marked as untrusted data.
5. Find what the run supervisor's forwarded verb carries of the asker's role and send it as `requestedBy`. If it carries
   none, stop and report: the footprint must widen to the forward door.

## Verify
`cargo test -p fgos --test fleet_query` (two machine homes on one host, the pattern of
`apps/fgos/tests/message_bus_world`): the cases of criterion 1. `fgos coding test run --base <branch point>`.

## Rollback
Revert the phase: the channel answers `not-ready` again.
