# Phase 03 — Two-level fencing

Discussion task T2 (§7 `#task-fencing`), design §6 component 2; decisions D3, D5. Criteria 2 and 3.

## Inputs

- `plans/discussions/ds-czb3fvckeo-host-aware-claims/DISCUSSION.md` §3 S4, S11, V19, proposal P2.
- Phase 01's `ClaimHolder.epoch` and the local `work-item.artifact-claim-set` event (which records the epoch this
  machine took).
- `apps/fgos/src/wiring/land.rs`: `running_plans`, `land_plan`, `admitted_scope`; `apps/fgos/src/wiring/land/refusal.rs`.
- `packages/work-item/rust/src/model/event.rs` (`Envelope`, `ArtifactClaimSet`), `model/view.rs` (the fold).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Hard level, land: when the branch serves a running plan (`land_plan`), read origin's claim ref for it through
   `ClaimRef::read_holder` before merging; refuse `claim-lost` (carrying the new holder, host and epoch) when the
   host is not this machine or the epoch is higher than the epoch this machine recorded for its own claim. Touch
   nothing on the branch or worktree; raise one coordination event `claim-lost` naming the plan, the branch and the
   new holder so the new holder decides to merge or drop.
2. Hard level, claim verbs: `--advance` and `--release` compare the origin epoch with the local one and refuse
   `claim-lost` the same way (the host check exists; the epoch check is new).
3. Soft level: the `Envelope` gains an optional `claimEpoch` written by `backlog set/link` from the local record's
   claim of the artifact (absent when the artifact has no claim). Writing never needs origin.
4. The fold: an event on an artifact whose `claimEpoch` is lower than the artifact's current claim epoch and whose
   writer machine is not the current holder is not applied; it is kept in the view as a review entry
   (`staleEpochEvents`), shown by `fgos backlog show <id>`.
5. Tests: S4 (holder offline, taken over, back, land refused, branch intact), S11 (both sides think the other is
   dead; only the one that reaches origin moves the claim), offline write then fold.

## Verify

`fgos coding test run --base <branch point>`; pass when the affected tests and the new tests above are green.

## Rollback

Revert the phase commit.
