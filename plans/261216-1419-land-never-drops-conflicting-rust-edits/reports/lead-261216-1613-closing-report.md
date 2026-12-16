# Closing report: a land never drops a branch's hand-written edits

**Result: done on main in `ae824a1cfe`.** A land now refuses a conflict in a listed file unless the regeneration gives
the same bytes from both sides. The audit up to that commit found no edit that has to be restored. Plain `fgos` keeps
the old behaviour until a release carries the fix.

## Acceptance criteria

| # | State | Evidence |
|---|---|---|
| 1 | met | `a_conflict_in_a_reformatted_file_with_different_edits_refuses_without_moving_remote`; failed on the base code, where the land succeeded |
| 2 | met | `a_conflict_outside_a_regenerated_block_refuses_without_moving_remote` and `a_conflict_in_a_listed_file_when_regeneration_does_not_run_refuses_at_once`; both failed on the base code |
| 3 | met | no test that existed before was changed; all land tests pass, the two named ones included |
| 4 | met | `a_formatting_only_conflict_as_the_only_change_under_non_empty_when_lands_regenerated` |
| 5 | met | `domains/coding/AGENTS.md` step 1 and `domains/coding/task-specs/implement-item.md`, "Output" |
| 6 | met | `cargo test -p fgos-supervision`: 491 passed. `fgos release check --worktree`: green on `3f11d4c81a` (ticket `c-397327-1797408425367`) |
| 7 | met | the audit below; findings mailed to the secretary |
| 8 | follow-up | live proof, owned by the supervisor (below) |

The implementation differs from the phase file in two places. Both came out of the review:

- Only the backlog index is left out of the comparison, not every file the door writes. The door changes a few fields
  of a plan or row file, so text in it could still have been lost.
- A conflicted path also counts when `when` is matched. Without that, a branch whose only Rust change is a
  formatting conflict would have been refused.

An independent reviewer read the first version and reported eight findings. Six were fixed and then rechecked as closed.
The other two concern file modes and are in row `p-qvudub6mti`. The last small cleanup was read by the lead only.

## Audit

Last commit audited: `ae824a1cfe`.

| Range | Merges replayed | Conflicts in hand-written files | Edits to restore |
|---|---|---|---|
| 2026-12-08 to `d9cf4aa606` | 274 | 26 | 0 |
| `d9cf4aa606` to `ae824a1cfe` | 4 | 0 | 0 |

One merge with three parents (`9852ec4c7d`) was skipped; the script cannot replay it.

**The two merges that lost lines.** The replacements on main work:

| Merge | Replacement | Test run |
|---|---|---|
| `6d77af7b85` | `2f4c389e75` | `a_doctor_probe_leaves_no_private_tmp_behind_and_allocates_none_under_home` passed |
| `93a6b6df66` | `8202520b19` | `an_index_recorded_for_another_corpus_root_starts_over_instead_of_being_waited_on` passed, with the other 12 tests in `thread_spaces.rs` |

In the first test's file, `confinement_cleanup.rs`, 4 of 16 tests failed when the lead ran it. In each, a dead process was
not recognised as dead. The likely cause is the lead's sandbox, which has its own process namespace; this was not
confirmed. The plan did not change that crate.

**The ten files merged by hand.** None lost a change:

| Merge | File | What the missing lines are |
|---|---|---|
| `23530a4a1a` | `apps/fgos/tests/supervision_verbs.rs` | a two-line comment |
| `3d85ad74d2` | `packages/run-supervisor/rust/src/head_request.rs` | naming the holder of a busy gate seat; `gate_busy_message` does it in the result and on main |
| `1551360cad` | `docs/platform/architecture-map.md` | rows of the generated contracts table |
| `74a12a613d` | `AGENTS.md` | five lines that are on main |
| `8e00880963` | `apps/fgos/src/wiring/supervision.rs` | two calls, both kept with the elapsed time in a variable |
| `d5d13b263e` | `apps/fgos/src/wiring/supervision.rs` | one line, kept with other indentation |
| `d5d13b263e` | `packages/supervision/rust/src/land.rs` | four lines, kept with other indentation |
| `f7343470b7` | `apps/fgos/src/wiring/backlog_host.rs` | the `show` branch, kept with other indentation |
| `6d77af7b85` | `apps/fgos/src/wiring/session_write_publish.rs` | a lint allowance; main has a wider one |
| `6d77af7b85` | `apps/fgos/src/wiring/supervision.rs` | one comment |

## Cost

The full regeneration took 236 s in this plan's own land, on a busy machine (load 39). A land with a conflict in a listed
file runs it twice, so it takes about that much longer. Other lands are not affected.

## Follow-ups

- **Criterion 8, owner supervisor.** On the first activated release that contains `ae824a1cfe`, run
  `audit-dropped-edits.py <scratch clone> ae824a1cfe..<activated commit>` and confirm that no land on main dropped an
  edit. The secretary is asked to open the row.
- **`p-qvudub6mti`.** The comparison does not see file modes: an executable bit can still be lost.
- **Until that release,** a lead merges main into the branch by hand before landing when a Rust file or a partly
  generated file conflicts.

## Cleanup

The land removed the phase's worktree and branch. It kept one internal record,
`land-4077393-1797412148131950529-3` (`land-cleanup-deferred: operation-id-conflict`), which is left to the supervisor.
