# Phase 02: Merged local branch delete in `fgos worktree remove`

Discussion §3 row 4 (q-4vnchzgdew A), D4. Criterion 6 (branch part).

## Inputs

- `packages/execution/checkout/src/remove.rs` (`remove`, `RemoveRequest`: the proofs a delivered checkout passes).
- `apps/fgos/src/wiring/worktree.rs` (`remove_delivered`, the `worktree remove` parsing at lines ~180-210 and ~585).
- `apps/fgos/src/wiring/workflow_advance.rs:57` (`delete_branch`: the one existing call of the Git port's
  compare-and-swap `delete_ref` with expected oid) and `packages/git/rust/src/refs.rs:822` (`delete_ref`).

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Run `impact` upstream on `fgos_checkout::remove` and `remove_delivered`; report the blast radius in the commit body.
2. `fgos worktree remove` takes a branch as well as a path: `fgos worktree remove --branch <name> --delivered-to
   <ref>` deletes a local branch with no checkout; a path whose checkout is on a branch removes the checkout and then
   deletes that branch. Both delete only when the branch tip is contained in `--delivered-to`, no process stands in a
   checkout of it, and no live claim names it; the delete is `delete_ref` with the tip read at the proof as expected
   oid, so a branch that moved in between is refused (`branch-moved`), never deleted.
3. The answer adds `branchDeleted` and `branchTip`; refusal codes are named in the verb's help and the command
   manifest text already describing `worktree remove` (no new verb).
4. Remote branches are never touched.
5. Tests in `packages/execution/checkout/tests/checkout.rs`: merged branch with no checkout is deleted; unmerged is
   refused and kept; a branch moved after the proof is refused and kept; a branch with a live process is refused.

## Verify

`cargo test -p fgos-checkout` and `fgos coding test run --base <branch point>`; pass when green.

## Rollback

Revert the phase commit; the delete path is the existing Git port call, nothing else changes.
