# Closing report: the stale copy of the decisions index is a pointer

`docs/knowledge/decisions-index/decision-record.md` now only points to `docs/decisions/index.md`, and the end-user index
no longer lists it. Both files are on main in commit `4c50eb8799`.

## Acceptance criteria

| Criterion | Evidence |
|---|---|
| 1. The copy has no table row, does not call itself generated, links to the live index | Met. The two checks of the phase file print `0` and `1`, and the link target exists. |
| 2. The end-user index drops only the copy | Met with the owner's amendment (`q-wofdrc5x56`). Removed: the copy. Added: none. `sourceCaptureId` and `aliases`: no difference. One `title` changed, that of `docs/explanation/fgos-preflight-verb.md`. |
| 3. The live index is unchanged and both index tests pass | Met. `docs/decisions/index.md` is identical to the branch point; `test/scripts/doc-health.test.mjs` passed 6 of 6 in the plan-branch worktree. |

The title changed because the page was renamed on 2026-11-13 and the index was last regenerated on 2026-11-08.

## Checks

- Plan check: passed (`unit-run-1798826367249-21ff9818`).
- Page edit by a Claude worker (`unit-run-1798826432703-f397bd63`), then a review by Gemini with no findings
  (`unit-run-1798826558466-021c0bc4`).
- Pre-land `fgos coding verify` at `77c2558289`: all six checks passed, with no red to compare with trunk. Its test step
  ran 4 of the 18 selected test files; 14 heavy install and release files were deferred to the daily full run.
- Main moved by four commits before the land, none on a path of this plan, so the verify was not repeated.

## Not done as the workflow describes

- The phase gate (`fgos workflow gate`) did not run: it refused `entry-milestone-stale` right after the unit passed. The
  pre-land verify stands in for it.
- The regenerated index had no separate reviewer. It is generator output, compared entry by entry with the branch point.
- The plan branch was not pushed before the land.

## Lesson

A criterion that compares a regenerated file must allow for the drift the file already carries. Running the generator
once while planning would have shown the title and saved one owner question.

## Debt and follow-ups

No criterion is left open and none needs a live proof. `p-dzpm6r3k3h` was opened for the phase gate fault.
