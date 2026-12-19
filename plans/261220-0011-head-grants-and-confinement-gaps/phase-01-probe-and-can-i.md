# Phase 01: Probe planned calls and can-i outside a head

Rows: p-dmuwwx53qu, p-24hbfnvlnd. Capability: `code:implement`.

## Inputs

- `test/live/head-grant-probe.live.mjs` (the planned-call switch near line 180; failure text `no planned call for verb`).
- `packages/session-host/contracts/head-permissions.v1.json` (every policy verb of every persona).
- `apps/fgos/src/wiring/supervision.rs` (`UNTUNABLE` and the tunable watcher keys; read only).
- `apps/fgos/src/wiring/can_i.rs` (local answer, commit `cc89d7b47f`).
- Evidence: `plans/261208-1813-confinement-live-after-rc/reports/probe-supervisor.json`, `probe-secretary.json`.

## Footprint

`test/live/head-grant-probe.live.mjs`, `apps/fgos/src/wiring/can_i.rs`, `changelog.d/head-grant-probe-calls.md`.

## Steps

1. Add a safe planned call for `session save`, `release check` and `supervisor widen`, each one the host refuses
   before it changes anything (as the existing calls do: an unknown ticket, a missing path); where no safe call
   exists, return a "not called" entry with its reason instead of `null`.
2. Change `watcher tune` to a key not in `UNTUNABLE`, set to its current value, so the call changes nothing.
3. Make the probe list any policy verb of the table it has no planned call for as a failed row, so a new verb
   cannot go unprobed silently.
4. In `can_i.rs`, add or extend the owning test: with `FGOS_HEAD_PERSONA` set it answers the table's decision;
   unset, it answers that no head persona applies (not an admission refusal). Fix the code only if the test fails.
5. Add the changelog fragment.

## Verify

`node --test test/live/head-grant-probe.live.mjs` (offline self-test) and
`cargo test -p fgos can_i` pass; `fgos coding test run --base c03ada21412b4c271dcdb5d000901dab41946bad` green.

## Rollback

Revert the phase commit.
