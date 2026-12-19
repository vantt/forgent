# Phase 01: Probe planned calls and can-i outside a head

Rows: p-dmuwwx53qu, p-24hbfnvlnd. Capability: `code:implement`.

## Inputs

- `test/live/head-grant-probe.live.mjs` (the planned-call switch near line 180; failure text `no planned call for verb`).
- `packages/session-host/contracts/head-permissions.v1.json` (every policy verb of every persona).
- `apps/fgos/src/wiring/supervision.rs` (`UNTUNABLE` and the tunable watcher keys; read only).
- `apps/fgos/src/wiring/can_i.rs` (local answer, commit `cc89d7b47f`), `packages/host-runtime/rust/src/catalog.rs`
  (the admission catalog; `slots.read` near line 661 is the pattern, and `catalog_contains_required_operations` its
  test), `packages/host-runtime/contracts/command-routes.json` (the `can-i` route: `accepted_flags`).
- Validation report `reports/validator-261220-0037-plan-validation.md`, finding 1 (both refusals, verbatim).
- Evidence: `plans/261208-1813-confinement-live-after-rc/reports/probe-supervisor.json`, `probe-secretary.json`.

## Footprint

`test/live/head-grant-probe.live.mjs`, `apps/fgos/src/wiring/can_i.rs`, `packages/host-runtime/rust/src/catalog.rs`,
`packages/host-runtime/contracts/command-routes.json`, `test/rust-host/command-routes.test.mjs`,
`changelog.d/head-grant-probe-calls.md`.

## Steps

1. Add a safe planned call for `session save`, `release check` and `supervisor widen`, each one the host refuses
   before it changes anything (as the existing calls do: an unknown ticket, a missing path); where no safe call
   exists, return a "not called" entry with its reason instead of `null`.
2. Change `watcher tune` to a key not in `UNTUNABLE`, set to its current value, so the call changes nothing.
3. Make the probe list any policy verb of the table it has no planned call for as a failed row, so a new verb
   cannot go unprobed silently.
4. Add `can-i.decide` to the admission catalog in `catalog.rs`, with the required-operations test extended. Today,
   outside a head, every `fgos can-i` call is refused `operation 'can-i.decide' not found in catalog`.
5. Let `can-i` take the argv it judges whole: everything after `can-i` (or after `--`) is the judged argv, so
   `fgos can-i release check --worktree <p>` is judged, not refused `unknown flag`. Keep `--json` and `--dir` only
   before the judged argv; update the route entry and `test/rust-host/command-routes.test.mjs`.
6. Owning test in `can_i.rs`: with `FGOS_HEAD_PERSONA` set it answers the table's decision for an argv with flags;
   unset, it answers that no head persona applies.
7. Add the changelog fragment.

## Verify

`node --test test/live/head-grant-probe.live.mjs` (offline self-test) and
`cargo test -p fgos can_i`, `cargo test -p fgos-host-runtime catalog` and
`npm test -- test/rust-host/command-routes.test.mjs` pass; from an unconfined shell on a dev host,
`FGOS_HEAD_PERSONA=lead npm run fgos:dev -- can-i release check --worktree /x` answers `allow`; `fgos coding test run --base c03ada21412b4c271dcdb5d000901dab41946bad` green.

## Rollback

Revert the phase commit.
