# Phase 3: ask a machine what it runs

## Inputs
Phases 1 and 2; discussion D15 to D19; `apps/fgos/src/wiring/message_bus.rs` and `message_bus/send.rs`;
`packages/fgosd/rust/src/files.rs` (project list, installed records);
`packages/host-runtime/rust/src/activation.rs`; `packages/identity/rust/src/bridge.rs` (`usable_peers`).

## Files
The footprint of row 3.

## Steps
1. Route `deliver` of `fleet-query` to `wiring/fleet`: a body with `answer` is a reply (design choice 2), else a request.
   Refuse the fleet channels when the process carries a head or session identity (a test run under an agent scrubs
   those variables). Answers follow design choice 2: `done`, or `refused` with the word in `code`.
   Register the fleet ledger in `store_host.rs` and its fold rule in `kept_rules.rs`, and record every refused query (`query-refused`, D10), each refusal
   word with a test; with no readable Store the query is still refused.
2. Answer `distribution.running-builds` from the real files at question time (D19); where only the installed version is
   known, say installed. Project the declared fields only, never a path.
3. `fgos fleet ask <machine> <query>` (machine id; a `replies/<id>/` older than a day is removed when a new one is
   written) with `--arg` and `--target-project` (design choice 4): pick a project shared with
   the machine (only projects whose activation is the running release), submit, wait on `<main>/.fgos/runtime/fleet/replies/<id>/`, default 30 s, at most
   50 s from a head, cancel on give-up. Check the reply's `seq` has no gap, else `incomplete`, with a test (a failed reply
   delivery is not retried and the next parts are dropped). For the machine-wide query only, on `unknown-channel` or
   `not-ready` try the next shared project, then answer `not-supported` (D17).
4. Manifest and route rows, `effect: read`, and the `allow` row for `fleet ask` on persona `head`, with a test that the
   table routes it to the host and a wiring test that a confined head's `fleet ask` goes through the window. Print remote text marked as untrusted data.
5. Send the asker's role as `requestedBy`: the forwarder sets the head role environment on the host verb
   (`head_request.rs`).

## Verify
Declare `fleet_query` as a `[[test]]` target in `apps/fgos/Cargo.toml` (`autotests = false`).
`cargo test -p fgos --test fleet_query` (two machine homes on one host, the pattern of
`apps/fgos/tests/message_bus_world`): the cases of criterion 1. `fgos coding test run --base <branch point>`.

## Rollback
Revert the phase: the channel answers `not-ready` again.
