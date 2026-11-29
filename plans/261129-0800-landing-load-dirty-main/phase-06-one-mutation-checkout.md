# Phase 6: One mutation checkout

Honors D6 (§6.6): `scripts/test-select-mutate.mjs` keeps one mutation checkout outside every worktree's cargo target,
or removes it at run end; a second full run reuses it. Criterion 6 (debt-ok). Capability: `code:implement`.

## Inputs

- DISCUSSION §3 F19; §6.6; backlog p-l54vuzupa5.
- `scripts/test-select-mutate.mjs:160-185` (`checkoutCargoTarget`: `$CARGO_TARGET_DIR/mutation-checkout`, "kept
  warm"; the comment explains why it must not share this checkout's target).
- Prior art: `git log --format='%h %s' -- scripts/test-select-mutate.mjs` (`50d6ae8571` gave it a target of its
  own, `8bbaac47d0` builds the checkout from a clone). Keep both reasons intact.
- `test/scripts/test-select-mutate.test.mjs`.

## Files it may write

- `scripts/test-select-mutate.mjs`
- `test/scripts/test-select-mutate.test.mjs`

## Steps

1. Read where the throwaway checkout itself and its cargo target live, and how a worktree's `CARGO_TARGET_DIR`
   changes both. Today each distinct target dir (each worktree without a shared target) grows its own 7-13G copy.
2. Choose one fixed location shared by every worktree of the repository and outside every worktree's target, keyed
   by the repository's common git dir (for example under the common dir's `fgos` runtime area, or the
   `.fgos/runtime/` of the main checkout resolved from `git rev-parse --git-common-dir`). Reuse the repo's existing
   path resolution for `.fgos/runtime` if one exists (`rg -n 'git-common-dir|commonDir' scripts src | head`); do not
   add a second resolver. If two concurrent runs could build into it at once, serialize with the repo's existing
   lock helper, or fall back to removing the copy at run end (D6 allows either); say which in the commit.
3. Test in `test-select-mutate.test.mjs`: `checkoutCargoTarget` (or its successor) answers the same path for two
   different worktree roots and target dirs, and that path is under neither target dir.
4. No changelog fragment: this script is the fgOS repository's own test tooling, not user-facing.

## Verify

`node --test test/scripts/test-select-mutate.test.mjs` green. Pass: the new test fails on the base tree (two paths,
each inside its target) and passes after.

## Rollback

`git revert` the phase commit; delete the shared copy by hand only through the worktree/cleanup rules (never a
computed `rm -rf` list).
