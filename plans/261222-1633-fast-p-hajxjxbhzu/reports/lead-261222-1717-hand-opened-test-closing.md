# Closing report: the hand-opened session test no longer depends on where it runs

The fix is on main as `9d363a2e4f`. The test now builds its own small project from two tracked files (the
`dispatch-decide-door` rule and the secretary persona) instead of reading the checkout's `.fgos`. Worktrees made by
fgOS do not carry that folder. No production code changed, and the test name and assertions are the same.

There were two causes, one behind the other. The project name was missing because the test's path ended in `..`; behind
that, the compiled rule set was missing too, so fixing only the path would have shown a second failure (found by
reading the code, not by running it).

## Criteria

1. Same result in both kinds of checkout: met. In a worktree without `.fgos` the test failed with "the project has no
   name" before the change and passes after it. It takes nothing from the checkout's `.fgos`, so the main checkout
   behaves the same by construction; it was not run there after the land. This test no longer turns an affected-test run
   red. Other tests still do in a worktree (below).
2. Pre-land verification: no new red against the branch point `63c863ab11`, but not an all-green run.

## Verification, tip `9a09a10d5f` against the branch point

| Check | Result |
|---|---|
| plan contract, authority, format, citations | pass |
| `session_rotation_hook` tests | 16 of 16 pass in the worktree without `.fgos` |
| Rust, `cargo test -p fgos` | 27 red; the same 27 are red at the branch point |
| Node, 102 affected files | 801 pass, 14 fail, 1 skipped; 13 of the 14 are red at the branch point |
| Independent review | no blocking finding |

The fourteenth Node failure runs only in a linked worktree. It stops on a read-only folder of the lead's sandbox, and
fails with the same error in two unrelated worktrees. 24 heavy Node files are left to the release run.

## Deviations

- `fgos coding verify` could not run in the lead's sandbox: it can take neither the test queue lock nor write evidence.
  Its checks were run one by one, with the documented `FGOS_FULL_SUITE_QUEUE=off`, one suite at a time. The branch
  point was a scratch clone with `.fgos` left out.
- The branch was brought up to main with a merge (`fgos run --sync main`), not a rebase: the sandbox cannot rebase.
- Of the regenerate step only the mutation census was run, in the scratch clone, and its result was not committed: one
  file digest in `packages/git/contracts/mutation-census.v1.json`. That file already had two stale digests on main.
- The case `wf-run-1797932242272-7ca65f84` did not reach `child-verified`. Its `cargo test --workspace` stops on two
  `fgos-human-gate` tests that have the same kind of fault; they are now row `p-yzjvdsi733`.

Impact analysis: active (GitNexus present). The change is inside one `#[cfg(test)]` function, so no caller is affected.

## Review findings

| Finding | Disposition |
|---|---|
| The test still reads the machine's global config | rejected: shared by every test that reads the effective config |
| It no longer notices a stale committed `rules.json` | rejected: `test/setup/instruction-projections.test.mjs` compares the staged file with a fresh render |

The findings of the plan validation are in `../dispositions.md`.
