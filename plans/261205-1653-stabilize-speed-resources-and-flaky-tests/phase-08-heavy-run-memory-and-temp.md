# Phase 8: Heavy runs get a memory cap and a disk temp dir

Parked: the code landed (7bed540227); the approved host step, dropping TMPDIR=/tmp/r from release.checks in .fgos/config.yaml (q-csrnafjhki A), is the owner's own write from their terminal (q-u2iwvx2cct A); p-q7rjys3wgu stays open until it lands; lifts: q-u2iwvx2cct


Capability: `code:implement`. Rows: `p-qetjbjkmwr`, `p-q7rjys3wgu`. Depends on phase 4 (`head_request.rs` tests) and phase 14 (`scripts/run-tests.mjs`, whose per-run temp root this phase moves to disk).
Owner answered q-qh7mdv4v6l A on 2026-12-05 (protected `release` key).

## Facts

- p-qetjbjkmwr: gate steps run in their own scope (`gate_step_scope`, `gate_step_argv` in
  `packages/run-supervisor/rust/src/head_request.rs`) with no `MemoryMax`, and `scripts/run-tests.mjs` starts its
  children with none, so an out-of-memory kill can hit `user@1000.service` and with it every timer. Parts 2 and 3 of the
  row are done (`plans/261204-1134-tiers-0-8-late-rows`, phases 7 and 11).
- p-q7rjys3wgu: `npm test` hits EDQUOT on `/tmp` (16 GB tmpfs with `usrquota`) under concurrent load; the release
  checks set `TMPDIR=/tmp/r` (`.fgos/config.yaml` `release.checks`), and `scripts/run-tests.mjs` (about :689-693) takes
  its temp root from it.

## Files

`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`scripts/run-tests.mjs`, `test/scripts/run-tests.test.mjs`, `core/config-standard/release.yaml`,
`core/config-schema/release.schema.yaml`, `.fgos/config.yaml`.

## Steps

1. A `release.gate` memory key (percent of RAM, default 60) in the standard and schema; `gate_step_argv` sets
   `MemoryMax` on the gate step's scope from it.
2. `scripts/run-tests.mjs` starts each child under the same cap when a user systemd manager is reachable (as
   `gate_step_scope` decides), else as today.
3. `release.checks` `TMPDIR` moves to a directory inside the check checkout on disk.

## Verify

`cargo test -p fgos-run-supervisor --test head_request` and `node --test test/scripts/run-tests.test.mjs` pass.

## Rollback

Revert the phase commit.
