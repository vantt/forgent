# Closing report: a stale pending row no longer blocks the backlog checkpoint

The fix is on main as `f1377ffb2c`. The checkpoint now skips a pending row file when the checkout already holds that
row at another path, and clears it from the pending store after a successful checkpoint. A refused checkpoint keeps it.

## Criteria

1. Code and test: met. `a_pending_row_the_checkout_already_archived_is_dropped_and_cleared` covers a stale row with
   frontmatter, one that is prose only, a fresh row that must still render, and a second checkpoint with nothing left to
   publish. With the old source it is refused `duplicate-id: backlog id 'p-aaaaaaaaaa' is used twice`; with the fix
   all 89 tests of `backlog_checkpoint` pass.
   State on fg-server2: checkpoints land, and each of the five named rows is on main once, in the archive. Their stale
   pending files were already gone before this land, so the new code was not exercised on them. The running fgos gets
   the fix with the next release.
2. Pre-land verification: no new red against the branch point `6c0ac6e85f`, but not an all-green run (below).

## Verification, tip `8b2fb0918b` against the branch point

| Check | Result |
|---|---|
| plan contract, authority diff, format | pass |
| citation drift | 10 findings in 3 backlog rows, the same 10 at the branch point; passes in the main checkout at 14:12 |
| Rust, `cargo test -p fgos` binaries | the only reds are sandbox limits. All but one were seen at the branch point too |
| Node, 102 affected files | 804 pass, 10 fail, 2 skipped; the same 10 fail at the branch point. 24 heavy files are left to the release run |
| Independent review | no blocking finding |

The one Rust red not seen at the branch point is the `session_rotation_hook` test of a hand-opened session. It reads
`.fgos/project.json`, which a stripped linked worktree does not hold; the branch-point copy was a plain directory. This
change does not touch that code.

## Deviations

- `fgos coding verify --base main` wrote no evidence: a head's sandbox cannot stage the git addon or write under
  `.fgos/runtime/coding/verify`. Its checks were run one by one, the citation and Node checks in a scratch clone.
  The Node run used the documented `FGOS_FULL_SUITE_QUEUE=off`, one suite at a time.
- The regenerate step changes `packages/git/contracts/mutation-census.v1.json`, and that was not committed: the owner's
  answer q-ldsbvej2cn limits writes to three files. The census was already stale at the branch point; this change adds
  two file digests to it.
- The case `wf-run-1797921570754-1e0454af` did not reach `child-verified`: its `cargo test --workspace` is red. The
  test it failed on was not named; the same binary has the sandbox reds above.

## Review findings

| Finding | Disposition |
|---|---|
| The first test failed for missing frontmatter, not `duplicate-id` | accepted, fixed, proven on the old source |
| No runtime proof | accepted, run by the lead with the pinned ONNX library |
| Nothing-left-to-publish case untested | accepted, covered |
| Producer committed | rejected: the runner makes that commit |
| The test does not assert the code of the old failure | rejected: the old-source run names it |

## Left over

The worktree `261222-1141-fast-p-pabnpvvakr-p01` was kept by the land (`worktree-live-cwd-preserved`) and handed to the
supervisor.
