# Phase 1: Gate lane, one per machine

Unparked by the supervisor (event 00a205779a29e7f0): claude, glm and openai are in the code:implement pool and bind. Rerun the unit with the soft preference `--provider claude` (different provider: gemini is at provider-limit on both accounts and the deepseek seat via pi hits backlog p-3jtwwzchjl); fall back to `--provider glm` if claude refuses on quota. Partial deepseek edits stay uncommitted in worktree 261201-1157-one-release-gate-per-machine-and-no-leftover-checkouts-p01: review them before building on them.

Capability: `code:implement`. Wave 1, no dependencies. Decision: D1 of `ds-sk6z2kthec` (q-tsonah3u7m, answer A).

## Inputs

- `plan.md` Outcome 1 and criteria 1-2.
- `packages/run-supervisor/rust/src/lanes.rs`: `LaneConfig` and `config_of` (20-39), `lane_dir` and `seat` (72-78),
  `sweep` (81-95), `take(lock_root, ceiling, wait_ms)` (99-117), `take_for` (119), `POOL_OVER` (141), `snapshot` (193).
  Owning test: `packages/run-supervisor/rust/tests/lanes.rs`.
- `packages/holder-lock/contracts/lock-registry.v1.json`: the `lane` row (99-107, machine scope, rank 80) and the
  `full-suite` lease (63-71). Before reusing `full-suite`, `rg` the word in Rust and Node sources; only tests and
  fixtures mention it today.
- `packages/run-supervisor/rust/src/head_request.rs`: `release_run` (about 2418, takes `ReleaseLock` at 2383-2402)
  and `release_check` (2748-2851); the checkout is made through `make_check_checkout` (2137-2184).
- Config keys: `core/config-standard/release.yaml`, `core/config-schema/release.schema.yaml`; the read helpers
  `required_capacity` / `config_value` (`apps/fgos/src/wiring/supervision.rs` about 907 and 3658) show how a key is
  read. `release` is in `protectedConfigPaths`; this phase adds standard defaults only and never edits
  `.fgos/config.yaml`.

## Files it may write

`packages/run-supervisor/rust/src/lanes.rs`, `packages/run-supervisor/rust/tests/lanes.rs`,
`packages/run-supervisor/rust/src/head_request.rs`, `packages/run-supervisor/rust/tests/head_request.rs`,
`packages/holder-lock/contracts/lock-registry.v1.json`, `core/config-standard/release.yaml`,
`core/config-schema/release.schema.yaml`.

## Steps

1. Generalise `lanes.rs` so `take` takes a pool name (`lane` for worker seats, `gate` for release gates) and the seat
   path is `<lockRoot>/<pool>/<k>.lock`. Worker seats keep their path and behaviour; their tests stay green
   unchanged.
2. Register the gate pool's lock path in the registry: rename `full-suite` if no code reads it, or else add one
   `release-gate` row (machine scope, rank 80).
3. Add `release.gate.ceiling` (integer, default 1, minimum 1) and `release.gate.waitSec` (integer, default 1800) to
   the release standard and schema.
4. In `release_run` and `release_check`, take a gate seat before the checkout is made and hold it until the gate
   ends. On timeout, settle the ticket `failed` with code `gate-lane-busy`; nothing is made. `release run` keeps its
   `ReleaseLock` (one release at a time), taken after the gate seat so the order is fixed.
5. Tests: `lanes.rs` covers the pool-named take (two pools do not share seats). `head_request.rs` covers a second
   gate at ceiling 1 being refused `gate-lane-busy` after a short configured wait, two gates at ceiling 2, and a
   killed holder's seat being freed.

## Verify

`cargo test -p fgos-run-supervisor --test lanes --test head_request` passes. Pass condition: criteria 1 and 2.

## Rollback

Revert the phase's merge commit; gates run without admission again.
