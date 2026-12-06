# Phase 13: Every shared cargo target has a budget sized to the disk

Capability: `code:implement`. Row: `p-owuhoifa2p` (the widened done-when of 2026-12-05 23:24). Runs first by the owner's
order of 2026-12-06 07:27 (disk).

## Facts

- At 23:21 on 2026-12-05 free disk on `/` fell to 1 GB. Cargo caches held about 200 GB. The release-check target
  `.fgos/runtime/release/cargo-target` (`RELEASE_CARGO_TARGET`, `packages/run-supervisor/rust/src/head_request.rs:46`)
  was 51 GB and has no budget. The land target (`fgos_git::LAND_CARGO_TARGET`) was 50 GB, under its 60 GiB
  `cleanup.landTargetBudgetGb`, so it was never trimmed while the disk was full.
- The trim door already exists: `trim_to_budget` (`packages/distribution/rust/src/targets.rs`) removes the oldest
  outputs first, and only while no process uses the directory. `trim_land_target` (`apps/fgos/src/wiring/worktree.rs`)
  runs it from `fgos worktree remove`, `fgos worktree targets` and the land verb's result, holding the land merge slot.
- No reader for disk total or free space exists yet. Phase 7 needs one too; this phase adds it and phase 7 reuses it.
- `head_request.rs` belongs to A1's open phases 9-10. This phase only reads `RELEASE_CARGO_TARGET` through its public
  path and never edits that file.

## Files

`packages/distribution/rust/src/targets.rs`, `packages/distribution/rust/tests/targets.rs`,
`apps/fgos/src/wiring/worktree.rs`, `packages/process/rust/src/facts.rs`,
`packages/process/rust/src/platform/linux.rs`, `core/config-standard/cleanup.yaml`,
`core/config-schema/cleanup.schema.yaml`.

## Steps

1. `fgos-process` reads a path's disk total and free bytes (`statvfs`) as one fact. Other platforms answer "unknown".
2. Add two keys to `core/config-standard/cleanup.yaml`, each with its schema: `releaseTargetBudgetGb` and
   `diskFreeFloorGb`. Set the defaults from a reading on this machine and state the reading in the closing report.
   `landTargetBudgetGb` stays. Phase 7 reads `diskFreeFloorGb`, so the free-disk floor has a single source.
3. `targets.rs` computes the effective budgets. When the configured budgets of every shared target plus the floor
   exceed the disk total, they shrink in proportion until the sum fits, and the result says the budgets were clamped.
   The shared targets are the land target, the release-check target and the seat target that phase 15 adds.
4. The trim also runs on a target that is under its budget when free disk is under the floor. It keeps the in-use rule:
   a target a process uses is kept whole and reported `kept: in-use`.
5. `trim_land_target` becomes one trim over every shared target, called from the same three places.
   `fgos worktree targets` lists the release-check target with its own kind.

## Verify

These tests in `packages/distribution/rust/tests/targets.rs` pass under `cargo test -p fgos-distribution --test targets`:

- an idle release-check target over budget is trimmed;
- budgets that exceed the disk total minus the floor are clamped;
- a target under its budget is trimmed while free disk is under the floor;
- a target in use is kept.

`cargo test -p fgos-process` and `cargo test -p fgos-config` pass.

## Rollback

Revert the phase commit. The keys go with it, and no data is lost: a trimmed output is rebuilt by the next build.
