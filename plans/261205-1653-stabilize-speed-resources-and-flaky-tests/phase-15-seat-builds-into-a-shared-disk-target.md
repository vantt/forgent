# Phase 15: A confined seat builds into a shared target on disk, never in the cage's /tmp, and runs its own tests

Capability: `code:implement`. The owner's order of 2026-12-06 07:27 names two items here: no cargo build in the
sandbox's `/tmp`, and B'. B' means a worker runs its own tests with one shared cargo build directory on disk. It was
settled after q-447cqc3vz5 = A ("B' vào A2") and relayed by lead:SUPERVISOR on 2026-12-06. Its backlog row is still
pending with the secretary. p-dkkodseo63 stays closed by A1 phase 12, and this phase supplies what that row's done-when
asked for. Depends on phase 13, which budgets the seat target.

## Facts

- `bwrap.rs` (about :869) gives every confined launch a private tmpfs `/tmp`. `point_cargo_at_land_target`
  (`packages/execution/checkout/src/provision.rs:388`) points a unit worktree's cargo at the main checkout's land
  target. That target is not bound into the cage: `LAND_CARGO_TARGET` appears nowhere under
  `packages/execution/engine/src/confinement`. A seat therefore cannot write it and falls back to a target under its
  in-memory `/tmp`. On 2026-12-06 such builds used 14 GB, and the OOM killer killed release run `c-2731034`
  (A1 `reports/phase-08-sandbox-node-tests.md`).
- A1 phase 8 found why a seat cannot run Node tests. `loadNativeAddon` loads only the activated release's addon, and a
  linked worktree has none. The route that works is the dev host inside the cage: an on-disk cargo target, the host
  binary, and `FGOS_HOST_BIN`.
- The resolver (`packages/execution/engine/src/confinement/policy/resolver.rs`) already binds the toolchain caches
  (`toolchain_cache_resources`, read-only) and sets their environment. A writable on-disk target is a resource of the
  same kind.
- Decided here: seats get their own shared target, `.fgos/runtime/seat/cargo-target`, not the land target. A confined
  worker's build outputs then never enter the target that land gates and release checks trust. The seat target is
  still shared across seats, so builds are reused.

## Files

`packages/execution/engine/src/confinement/policy/resolver.rs`, `packages/execution/engine/tests/confinement_policy.rs`,
`packages/execution/checkout/src/provision.rs`, `core/config-standard/runner.yaml`,
`core/config-schema/runner.schema.yaml`, `docs/platform/agent-confinement/spec.md`,
`packages/config/contracts/fixtures/repo-differences.v1.json`, `packages/config/contracts/fixtures/registry-defaults.v1.json` (the new key is recorded there),
`packages/git/rust/src/land.rs` (the seat target path is one constant beside `LAND_CARGO_TARGET`, imported by
checkout, engine and distribution), `packages/execution/checkout/tests/checkout.rs`,
`packages/distribution/rust/src/targets.rs`, `apps/fgos/src/wiring/worktree.rs`,
`changelog.d/261207-1100-seat-builds-into-a-shared-disk-target.md`. Depends on phase 7 (fixtures order).

## Steps

1. Prove the route first. In one confined round on a linked worktree, start from today's cage plus a writable on-disk
   target, the host binary and `FGOS_HOST_BIN`. Run `node --test` on a test that loads the git addon and the YAML door,
   and record which binds it needed. Write the result in `reports/phase-15-seat-target.md`.
2. Make a seat with a write worktree get a resource that binds the seat target read-write and sets `CARGO_TARGET_DIR`
   to it. A `CARGO_TARGET_DIR` under `/tmp` in the launch environment is replaced by the seat target, and the result
   names the replacement.
3. Give the seat the dev-host binds that step 1 proved, under one `runner.confinement` setting in the standard config
   with its schema. The setting is on by default, as the owner chose B'. The cage stays read-only everywhere else.
4. `point_cargo_at_land_target` points unit worktrees at the seat target instead, so seat-run cargo and host-run cargo
   in a unit worktree share one directory.
5. The agent-confinement spec states the seat target, the dev-host binds and why the land target stays out of the cage.

## Verify

These tests in `packages/execution/engine/tests/confinement_policy.rs` pass under
`cargo test -p fgos-execution-engine --test confinement_policy`:

- a write seat binds the seat target read-write;
- a `/tmp` `CARGO_TARGET_DIR` is replaced;
- the land target is never bound.

The live check is one `fgos run` on a Node phase with `--verify "node --test <file>"`. It must report the real pass or
fail, and its unit run id goes in the phase report.

## Parking rule

If step 1 shows that the binds need `packages/execution/engine/src/confinement/driver/bwrap.rs`, this phase is parked
until A1 phase 5 is done, because that file is in A1 phase 5's footprint. It is then widened through
`fgos supervisor widen`.

## Rollback

Revert the phase commit. Seats fall back to today's cage. The seat target is a cache and is trimmed or removed by
phase 13's door.
