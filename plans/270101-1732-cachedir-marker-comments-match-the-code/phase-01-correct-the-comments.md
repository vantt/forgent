# Phase 1: Correct the comments

Capability: `code:implement`.

## Inputs

- `plan.md` of this directory: the table under Outcome and the acceptance criteria.
- `packages/git/rust/src/land.rs`: `write_cachedir_tag`, doc comment and body.
- `packages/git/rust/tests/land.rs`: the comment above
  `write_cachedir_tag_completes_a_partial_marker_and_leaves_anything_else_alone`.
- `packages/distribution/rust/src/targets.rs`: `mark_head_dir`, `mark_real_dir`.
- `packages/distribution/rust/tests/targets.rs` (read only): `filled_land_target` writes an empty marker; the two tests
  named in criterion 1 expect 301 bytes plus the signature, which holds only when the marker was completed.

## Files this phase may write

`packages/git/rust/src/land.rs`, `packages/git/rust/tests/land.rs`, `packages/distribution/rust/src/targets.rs`.

## Steps

1. Test comment: replace the claim that the distribution trim tests only mark an absent name. Name the two tests of
   criterion 1 as proof of the empty case, and say this file runs on Linux only while they do not.
2. Doc of `write_cachedir_tag`: add that a failed create or first write, and a failed reopen or write of the repair, is
   returned as an error, and that the next call completes what a failed write left. Keep the existing sentences that are true.
3. Docs of `mark_head_dir` and `mark_real_dir`: say the marker is written when there is none and completed when it is
   incomplete: a plain file holding only the start of the signature, or nothing. Other content is left alone.
4. Write no plan id, row id or phase number in a comment. Change no line that is not a comment.

## Verify

Commit first, then run, with `<base>` the branch point:

```bash
git diff --name-only <base> HEAD -- . ':!plans/270101-1732-cachedir-marker-comments-match-the-code'
git diff -U0 <base> HEAD -- . ':!plans/270101-1732-cachedir-marker-comments-match-the-code' | grep -E '^[+-]' | grep -vE '^(\+\+\+|---) ' | grep -vE '^[+-][[:space:]]*//'
fgos coding test run --base <base>
```

Pass: the first command lists exactly the three files, the second prints nothing, and the third exits 0 or has only trunk red. `--base` only
selects the tests, so a red test counts as trunk red only when the same test also fails at `<base>`;
`fgos coding verify` makes that comparison before the land. A reviewer who did not write the change reads each comment
against the code.

## Rollback

Revert the phase commit.
