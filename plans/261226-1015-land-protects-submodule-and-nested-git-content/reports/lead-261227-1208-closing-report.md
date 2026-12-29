# Closing report: a move of a checkout never deletes what a submodule path or a nested repository holds

The plan is on main as `4bfc8c1587` (2026-12-27, one land point for both phases; phase 1 alone would have left Sync
unprotected). All seven `[core]` criteria are met. There is no live-proof criterion and no debt.

## Evidence

| criterion | proof on main |
|---|---|
| 1 | `replaced_submodule_and_nested_repository_content_is_preserved`, `refs_remote.rs`; all shapes red before the fix |
| 2 | `moves_that_keep_submodule_and_nested_repository_content_are_not_collisions`, same file; green before and after |
| 3 | `land_refuses_to_replace_submodule_or_nested_repository_content`, `land.rs`; `catch_up_refuses_to_replace_submodule_or_nested_repository_content`, `land_push_catch_up.rs`; both red before |
| 4 | `sync_refuses_a_merge_that_would_overwrite_ignored_content`, `scoped_commit_sync.rs`; six cases red before |
| 5 | `refused_hook_keeps_an_existing_nested_repository_and_removes_a_new_one`, same file; ignored half red before |
| 6 | `git grep "Known older gaps" 4bfc8c1587 -- docs/platform/git/spec.md` finds nothing |
| 7 | the affected tests in the pre-land verify pass; the test files gained 642 lines and lost none |

The red runs of criteria 4 and 5 were repeated by the reviewer. Those of criteria 1 and 3 are the worker's report only.

- Phase 1: `unit-run-1798297814413-42566f5a`, commit `17a2399cb5`. Phase 2: `unit-run-1798308757449-ed6bf213`, commit
  `978186c1e1`. Each passed one reviewer and one red-team reader on other models, with no finding.
- Pre-land verify: `passed`, all five checks green, on tree `a78f9c085c` against main `4b617278b9` (ticket
  `c-37557-1798345324720`). Main then gained three discussion files; the landed bytes of the plan's files equal the
  verified ones.
- One Sync costs about 160 to 210 ms more (median 1159 ms without, 1372 and 1317 ms with), on a scratch copy of this
  repository's history.

## Found on the way

- In the nested-repository case a land deleted nothing before this plan: it failed by accident with
  `snapshot-parent-unreadable`. The catch-up did delete it. A land that turns a tracked directory into a file still
  fails that way: row `p-fwlte3jfoo`.
- The Host steps table of `plan.md` names the branch `261226-1015-land-protects-submodule-and-nested-git-content/plan`.
  The branch that landed is `land-protects-submodule-and-nested-git-content/plan`.

## Obstacles, recorded as friction

- A provider error (`stopReason: error`, no content) was settled as a pass, twice, so a merge conflict was left in place
  (`run-pass-without-claim`). The sync ran on the `code:implement` capability instead.
- The phase worktree refused a sync over a file that equals HEAD but carries the skip-worktree bit
  (`sync-refused-skip-worktree-leftover`). Phase 2 was merged straight into the plan branch, which already held main.
- `fgos coding verify` could not run in the plan-branch worktree because of the `.fgos/installation` link (row
  `p-kbt7sccrmj`), nor in a new worktree, which has no `.fgos` (`verify-fresh-worktree-has-no-fgos`). It ran in a third
  worktree holding the same tree, prepared by a writing run.
- The first verify passed too, but main changed `refs_remote.rs` during its 57 minutes, so a second one was needed.

## Not checked

`fgos coding authority render` did not run: the sandbox refused it. The verify's `authority` check passed. Custom merge
drivers, other Git versions, macOS and Windows were not tried.

## Left behind

- The four cases of this plan are open; a lead may not close them, and the keeper closes cases of `done` plans.
- The worktrees `-plan`, `-p01`, `-p02` and `-verify` and their branches stay for the keeper. All are clean and delivered;
  `fgos worktree remove` refused the last three because they hold ignored files (`worktree-ignored-bytes-preserved`).
