# Phase 01 — Claim with epoch, one door

Discussion task T1 (§7 `#task-claim-epoch`), design §6 component 1; decisions D1, D3. Criterion 1.

## Inputs

- `plans/discussions/ds-czb3fvckeo-host-aware-claims/DISCUSSION.md` §3 V1-V6, §6 component 1.
- `packages/work-item/rust/src/lib.rs` (`ClaimHolder`, `ClaimRef`).
- `apps/fgos/src/wiring/backlog_door.rs`: `GitClaims` (`publish`, `create`, `advance`, `read_holder`, `delete`),
  `refuse_held`, `refusal_text`, the release on `handed-to-ready`.
- `packages/supervision/rust/src/portfolio.rs`: `admission_hold`, `planner_claim` (dead: tests only),
  `claim_planner_on_record`.
- `apps/fgos/src/wiring/head_session/start.rs`: `origin_hold` (reads `plan.md` frontmatter at origin's tip).
- `apps/fgos/src/wiring/supervision.rs`: `claim_planner`, the fast lane `FastLaneDoor`.
- `packages/identity/rust/src/signing.rs`: `sign`, `verify` (read only; widen through `fgos supervisor widen` if a
  change is needed there).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Extend `ClaimHolder` with `epoch: u64` and `handle: String`. The ref commit message becomes
   `{holder, host, handle, epoch, base, at, nonce, sig}` where `sig` is `fgos_identity::signing::sign` over the
   canonical JSON without `sig`. `create` writes epoch 1; `advance` keeps the epoch (same machine); a missing
   epoch reads as 0 and a missing `sig` as unsigned legacy (read, advance and release still work). Reading a ref
   whose `sig` does not verify (`fgos_identity::signing::verify`), or whose signature's `machine_id` is not the
   ref's `host`, refuses `claim-signature-invalid`. Carry `epoch` in `ArtifactClaimSet` (`model/event.rs`, the
   events contract) and in the folded claim of the view (`model/view.rs`), so land and the fold can read the epoch
   this machine took.
2. The handle is the calling session's Identity handle (`fgos identity session`), resolved by the door, never passed
   by the caller.
3. One refusal builder: keep `refuse_held` + `refusal_text` in `backlog_door.rs` as the only place that formats
   `held-other-machine:<host>` / `held-claimed:<role>`; expose it to the supervision crate through the door's
   answer (the refusal code and carries), and delete the `format!` copies in `portfolio.rs` and `start.rs`.
4. Delete `planner_claim` and `PlannerClaim` paths only it uses; retire its tests in
   `packages/supervision/rust/tests/portfolio.rs` and `tests/standing_order_source.rs` (behaviour owned by the
   `claim_planner_on_record` tests and `apps/fgos/tests/backlog_door.rs`; name them in the commit).
5. Lead-start: `origin_hold` reads the claim through `ClaimRef::read_holder` (`held-lead:<role>@<host>` when the
   holder is another machine and the plan runs, `held-other-machine:<host>` otherwise); drop the frontmatter read.
6. Release the claim when an item goes `done` or `withdrawn` through the door (spec says so; door does not today).
7. Add or extend tests: signed ref round trip, legacy ref read, epoch on create/advance, one refusal text, lead-start
   from the ref, release on `done`/`withdrawn`.

## Verify

`fgos coding test run --base <branch point>`; pass when the affected tests and the new tests above are green.

## Rollback

Revert the phase commit on the plan branch.
