# Phase 1: Checkpoint asks only about real conflicts, under the right plan

Rows: p-3inolwgcni (false question after draft to ready), p-tdsq6msanu (question filed under the wrong plan).
Capability: `code:implement`.

## Inputs

- `plans/backlog/p-3inolwgcni-*.md`, `plans/backlog/p-tdsq6msanu-*.md`: each row's Done when.
- `docs/platform/work-state/spec.md`, paragraph "Render and reverse load".
- `apps/fgos/src/wiring/backlog_checkpoint.rs`: the reverse load (the `candidates` loop; the `None =>` branch of
  `ledger.renders.get(&target)` builds `last_text` from `render_artifact_keeping` and `since` from events after the
  last `Imported`; `unrendered_tip_fields` and `prior_field_snapshots` absorb store values already rendered). Also
  `question_ref`, which already tries the conflicting path before `request.committing` (17f43a2d59).
- `apps/fgos/tests/backlog_checkpoint.rs`: `reverse_load_asks_on_both_sides_once_and_keeps_the_stores_value` and the
  scene helpers (`rendered_row`, `scene.land`, `scene.asked`).
- Live example: open owner question q-qxlnqvop5v (plan 261219-2224-coding-toolchain-port-rust-first, `status`
  changed in the file and in the store).

## Files it may write

- `apps/fgos/src/wiring/backlog_checkpoint.rs`
- `apps/fgos/tests/backlog_checkpoint.rs`
- `docs/platform/work-state/spec.md`
- `changelog.d/261219-2357-checkpoint-asks-only-real-conflicts.md`

## Steps

1. Reproduce first. In `apps/fgos/tests/backlog_checkpoint.rs`, write a test titled for the behaviour, for example
   "a plan landed as draft and set ready through the door checkpoints with no owner question". It lands a new plan
   file with `status: draft` (no checkpoint yet, so no ledger entry and no `Imported` event), sets `ready` through
   the door, runs the checkpoint, and asserts that no question was asked and the render says `status: ready`. Run it
   on the unfixed code and confirm it fails with a both-sides question. Why no existing test proves this: the
   both-sides test starts from a rendered row, never from a never-checkpointed artifact.
2. Fix the cause in the reverse load's no-ledger branch. For a target with no `Imported` event, a tip field whose
   value equals the value in the commit that created the file is the artifact's origin, not a hand edit. The store's
   later write replaces it with no question (mark it like `unrendered_tip_fields`: `BothSides`, store wins, nothing
   asked). Read the creation value through the existing git read the checkpoint already uses for tip text; reuse it,
   and add no new git door. Keep the change inside the existing classification. No new field, event kind or ledger
   format.
3. In the same test, prove the other side: on a plan that has been checkpointed (a ledger render exists), a hand edit
   of `status` plus a store write of `status` after that render still files exactly one question.
4. p-tdsq6msanu: extend `reverse_load_asks_on_both_sides_once_and_keeps_the_stores_value` with a land of two plan
   files where the conflicting one is second in `committing`, and assert the question's `reference` is
   `plan:<second plan dir>`. If it fails, fix `question_ref` so the conflicting path is tried first. Today's code
   already does that, so a pass is expected.
5. Update `docs/platform/work-state/spec.md` "Render and reverse load" in place (grow the paragraph; add no new
   section). State both facts: a never-checkpointed artifact's creation values are the base that store writes
   replace silently, and a both-sides question is filed under the conflicting file's own plan or discussion.
6. Write `changelog.d/261219-2357-checkpoint-asks-only-real-conflicts.md` with one `- Fixed:` bullet.

## Verify

- `cargo test -p fgos --test backlog_checkpoint` passes. The new test failed before step 2.
- `fgos coding test run --base <branch point>` is green.
- Pass condition: acceptance criteria 1, 2 and 3 of `plan.md` hold.

## Rollback

Revert this phase's commit on the plan branch. Nothing outside the worktree is touched.
