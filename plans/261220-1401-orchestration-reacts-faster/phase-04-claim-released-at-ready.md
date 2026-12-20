# Phase 04: A planner's claim ends when the plan goes ready

Row: p-4zk57qmynl. Capability: `code:implement`.

## Inputs

- `apps/fgos/src/wiring/backlog_door.rs`: the artifact status write behind `fgos backlog set plan:<dir> --status
  ready`, `release` (`check_claim_release`, `claims.delete`, `ArtifactClaimReleased`).
- `packages/supervision/rust/src/wake.rs` `admit_on_record` (read only): admission takes the claim and refuses
  `held-claimed:<role>`.
- `packages/work-item/contracts/backlog-door.v1.json`: the `set` verb's documented effects.
- Row evidence: plans 261219-0124 and 261219-0244 refused `admission-claim-refused:held-claimed:lead:S6A` on
  2026-12-18/19 until a manual `fgos backlog claim --release`.

## Footprint

`apps/fgos/src/wiring/backlog_door.rs`, `apps/fgos/tests/backlog_door.rs`,
`packages/work-item/contracts/backlog-door.v1.json`, `changelog.d/261220-1401-ready-releases-claim.md`.

## Steps

1. When `set` writes `status: ready` on a `plan:<dir>` artifact and the writer's role holds that plan's claim,
   release the claim in the same write through the existing release path (claim ref deleted, then
   `ArtifactClaimReleased` with reason `handed-to-ready`). If the release fails, the status write is refused with
   the release's code (nothing half-written).
2. A writer that does not hold the claim leaves it untouched; a plan with no claim is unchanged.
3. Document the effect on `set` in `backlog-door.v1.json`.
4. Tests in `apps/fgos/tests/backlog_door.rs`: holder sets ready, claim gone, release event recorded; another
   writer sets ready, claim held; admission-style claim by a new role then succeeds.
5. Changelog fragment (`- Fixed:`).

## Verify

`cargo test -p fgos --test backlog_door` pass; `fgos coding test run --base 466741509ac81b8a6755d415369230906cdc61e5` green.

## Rollback

Revert the phase commit.
