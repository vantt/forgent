# Phase 1: Admission sees parked phases, ranks by the standing order, names its refusal

Capability: `code:implement`. Wave 1. Rows: `p-qo6dsjzbfu`, `p-24daj7rjgg`, `p-tr2u3bdlce` (part 1).

## Inputs

- `plan.md` Outcome 1, criterion 1; the three rows (Done when).
- `apps/fgos/src/wiring/supervision.rs` near 935: the stale check compares a bare `read_plan` with the plan that
  `packages/supervision/rust/src/portfolio.rs` near 196 `attach_parked` filled, so a plan with a parked phase always
  looks changed.
- `portfolio.rs` near 356-370 `order` (priority, then `created`, then directory name).
- `plans/standing-orders.md` § "2026-11-30 10:05: finish November first" (origin month from the plan directory prefix;
  `created` for discussions and rows; running items and prerequisites may continue).
- `packages/supervision/rust/src/wake.rs` near 536-543 (`publish-failed:{code}` only).
- Config standard: `core/config-standard/supervisor.yaml`, `core/config-schema/supervisor.schema.yaml`.
- Tests: `apps/fgos/tests/supervision_verbs.rs`, `packages/supervision/rust/tests/{portfolio,wake}.rs`.

## Files it may write

`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`,
`packages/supervision/rust/src/portfolio.rs`, `packages/supervision/rust/src/wake.rs`,
`packages/supervision/rust/tests/portfolio.rs`, `packages/supervision/rust/tests/wake.rs`,
`core/config-standard/supervisor.yaml`, `core/config-schema/supervisor.schema.yaml`, and its report.

## Steps

1. Make the stale compare read both sides the same way (both with parked phases attached, or both bare), so only a
   real change to `plan.md` refuses `admission-plan-stale`. One owning test in `supervision_verbs.rs` covers both
   cases.
2. Add one supervisor key for the origin-month floor (default `2611`, the 10:05 order) and rank at one priority:
   items at or after the floor first, then the existing order. Prove the order in `tests/portfolio.rs`.
3. On a failed admission publication, record the item and the rule with the code where `supervisor plans` and the
   wake span read it; prove it in `tests/wake.rs`.

4. (Added after review, lead's decision.) The first try at step 3 (branch `tier-8-delivery/p01b`, not landed)
   parsed the item and rule out of the refusal's prose; review showed it names the wrong rule for the row's own case
   (`item-invalid` instead of `drift-done-item-plan-running`) and invents an item from git stderr. Do it with a
   structured carrier instead: the backlog-index builder's invalid error (`portfolio.rs`, `CommitIndexError::Invalid`
   near 843/919) carries each `{item, rule}` it found; the land door's refusal (`land.rs`, `LandRefusal`) carries that
   list as a field, not prose; `publish_edit` in `apps/fgos/src/wiring/session_write_publish.rs` returns it; `admit`
   in `apps/fgos/src/wiring/supervision.rs` passes it to `wake.rs`, which writes every pair and falls back to the bare
   code when the list is empty. Move every caller of the changed signatures in the same change (L10); no prose parsing.
   Runs after phase 7 lands (shared `portfolio.rs` and `wiring/supervision.rs`).

## Verify

`cargo test -p fgos-supervision`; `cargo test -p fgos --test supervision_verbs`. Pass condition: criterion 1.

## Rollback

Revert the phase's merge commit.
