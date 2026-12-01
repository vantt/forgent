# Closing report: no new Node files guard

Status: done. Phase 1 landed on main as `976734d88f` (branch `no-new-node-files-guard/p01`, tip `35d127e2d5`,
based on main `1ac4e415b6`). Phase 2 needed no merge of its own: the phase 1 branch sat on the main tip, and main
gained or lost no `.mjs` under `src/` or `scripts/` before the land, so the gated tip was the integrated tree.

## Criteria

| # | Mark | Evidence | Result |
|---|---|---|---|
| 1 | core | `test/node-files-baseline.txt` has 348 path lines, equal as a set to `git ls-files` filtered by `^(src|scripts)/.*\.mjs$` on `1ac4e415b6` (compared by the lead and by the reviewer) | met |
| 2 | core | `test/architecture.test.mjs`: fixture test of `checkNodeFileList` (unlisted, missing, trailing `# reason:`) and the real-tree test; both pass in gate `c-4585-1796105242412` and in the land gate `c-7863-1796107109155` | met |
| 3 | core | `trackedSourceFiles` reads `git ls-files -z`; the fixture test proves an untracked `src/scratch.mjs` in a scratch repo is not counted | met |
| 4 | core | `fgos release check --worktree <p01>` ticket `c-4585-1796105242412`: `green: true`, `npm test` exit 0, `cargo test --workspace` exit 0, tip `35d127e2d5` | met |

## Gate history

- `c-7842-1796102623065` (earlier session) was red on the same tip: one test,
  `test/scripts/test-select-mutate.test.mjs:364` ("a real mutant (m-edit-1) ..."), failed because its inner
  `cargo build -p fgos` exited 101. The change touches only a test file and a text list. In about 150 earlier
  gate logs on this machine that test failed 8 times, including supervisor gates today (`c-2181423-1796101007458`,
  `c-2301945-1796094560775`). This is an intermittent failure that has nothing to do with this plan. The rerun
  `c-4585` was green.
- `c-17681-1796104503262` (earlier session) was started on worktree p02, whose HEAD was an older main commit
  without phase 1. It proves nothing for this plan. It reads `runner-gone`, but its log was still growing at
  13:07; there is no cancel verb.

## Review dispositions

The reviewer (subagent, on `git diff origin/main...HEAD` against the phase file) found nothing blocking.

1. The phase 1 brief's `git ls-files 'src/**/*.mjs' ...` gives 292 files, not 348: without `:(glob)` the
   pathspec drops top-level files. Accepted. The brief is corrected in this land, and the code was already right.
2. The header comment says "exactly one line", but a duplicate baseline line passes. Rejected: a duplicate can neither
   let a new file in nor keep a deleted one, so criteria 1-3 hold. Only the wording is stronger than the check.
3. Sort order is not enforced after creation. Rejected: criterion 1 requires it only at creation.
4. The scratch-repo `git` calls inherit `GIT_DIR` and similar variables. Rejected: no hook runs the suite, and this matches the rest of the file.

## Cleanup

- p01 worktree: removed by the land door.
- p02 worktree `/home/vantt/projects/forgent-worktrees/261201-1155-no-new-node-files-guard-p02` (branch
  `no-new-node-files-guard/p02`, tip `5770c50bbc` already on main, no commits of its own): superseded. Handed to
  the supervisor for `fgos worktree remove --delivered-to main`. Release check `c-17681` may still be running in it.

## Debt

None.
