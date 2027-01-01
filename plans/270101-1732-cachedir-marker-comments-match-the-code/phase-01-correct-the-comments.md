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
2. Doc of `write_cachedir_tag`: add that a failed first write or repair write is returned as an error, and that the next
   call completes what a failed write left. Keep the existing sentences that are true.
3. Docs of `mark_head_dir` and `mark_real_dir`: say the marker is written when there is none and completed when it is
   incomplete.
4. Write no plan id, row id or phase number in a comment. Change no line that is not a comment.

## Verify

Commit first, then run, with `<base>` the branch point:

```bash
git diff -U0 <base> HEAD -- packages | grep -E '^[+-]' | grep -vE '^(\+\+\+|---) ' | grep -vE '^[+-][[:space:]]*//'
fgos coding test run --base <base>
```

Pass: the first command prints nothing while `git diff --stat <base> HEAD -- packages` lists exactly the three files,
and the second passes with no new red against `<base>`. A reviewer who did not write the change reads each comment
against the code.

## Rollback

Revert the phase commit.
