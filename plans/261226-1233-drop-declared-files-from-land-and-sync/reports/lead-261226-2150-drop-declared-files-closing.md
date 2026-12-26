# Closing report: declared files leave Land and Sync

Delivered by commit `685bff32cd`, merged with main on the plan branch. The pre-land verify runs on the tree that holds
this file; its answer is in the evidence directory `.fgos/runtime/coding/verify/<tree>/` and in the land note.

| criterion | evidence |
|---|---|
| 1, no declared-file symbols in `packages` | search of `packages`: no match |
| 2, 755/644 add refused with the file named, main unchanged | `a_prepare_that_fails_after_the_candidate_exists_removes_it_and_names_the_refusal` |
| 3, old records in both forms read and recover | `intent_recorded_with_declared_files_by_an_earlier_release_reads_and_compacts`, `recovery_of_a_land_record_with_declared_files_reconciles_both_recorded_forms`, `recovery_of_a_sync_record_with_declared_files_continues_and_aborts_but_cannot_be_asked_again` |
| 4, digests unchanged | fixed values in the unit tests of `land.rs` and `sync.rs`; a reviewer and a red-team reader each rebuilt both from the old serialized form |
| 5, Git and Land tests pass, spec updated | host verify of `685bff32cd`: fgos-git 140 unit and 38 land tests, fgos-land 77 |

Reviews: two rounds by two readers on other models, all pass. One minor finding stays open: the report of the worker shows
the 755/644 failure by removing the naming line from the new code, not by a run on the old code.

Not checked: `apps/fgos/tests/windows_git_custody.rs` does not compile on Linux, so only a search covers it.

Differences from the procedure:

- The phase branch did not merge the plan branch first. A hidden `rules.json` in its worktree blocks that merge
  (`p-e3arjew7jh`). The two sides changed no file in common, so the phase merged straight into the plan branch.
- `build:skills` and the one-door scan could not run in the confined session. This change touches no skill source, and
  the test suite runs the scan.
- The plan branch was not pushed: `plan-branch-push` only reads the main checkout, where this session runs.

Debt: none.
