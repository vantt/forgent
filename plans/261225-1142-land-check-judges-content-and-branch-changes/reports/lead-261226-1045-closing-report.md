# Closing report: a land refuses only over a file it would overwrite

`fgos land` and the main-checkout catch-up no longer refuse `main-checkout-dirty-overlap` for a dirty file that only main
changed, or that already holds exactly the incoming content. The file is never written. Landed on main as `bd6e47e923`
(2026-12-26); the landed files are identical to the commit the closing gate checked, `9aef6606de`.

The rule works for a user only once a release carries it: plain `fgos` runs the activated release.

## Evidence

All seven criteria are `[core]` and met. Their proof tests passed in the host check of `9aef6606de`.

| Criterion | Proof |
|---|---|
| 1. An equal file goes through | `a_dirty_path_already_at_the_incoming_content_does_not_refuse_the_move`: nine cases, by land and by catch-up |
| 2. A file that would lose bytes still refuses | `a_dirty_path_that_would_lose_bytes_still_refuses_beside_an_equal_one` |
| 3. A file only main changed does not refuse | `prepare_judges_only_the_paths_the_candidate_writes` |
| 4. A path only the candidate writes refuses before the push | `prepare_refuses_a_dirty_path_only_the_candidate_writes_and_leaves_nothing_behind` |
| 5. Recovery after a kill at any step | the land crash matrix, run a second time with equal files, and `an_interrupted_catch_up_with_an_equal_dirty_path_is_settled_by_recovery` |
| 6. `fgos land <branch>` lands and pushes over an equal file | `a_branch_land_goes_through_over_a_main_checkout_file_already_at_its_content` |
| 7. The specs state the rule | Git spec sections 3, 9 and 20; land spec sections 3, 4 and 6 |

- Closing gate, ticket `c-56396-1798253273482`: green, `noNewRed`, all four checks exit 0.
- With the index write taken out, the tests of criteria 1, 5 and 6 fail; with recovery's search taken out, those of
  criterion 5 fail. The worker ran these trials; nobody repeated them.
- Reviews: each phase and the last merge were reviewed on two other model families. No blocking finding is open;
  `dispositions.md` lists every finding.

## Why this way

Restoring the old file and then moving was tried first and failed: a restored file that Git does not see as clean makes
the tree move refuse after main has moved. So only Git's index takes the incoming entry. Comparing only raw bytes, or
only what Git would store, each refuses files that are equal in the other sense.

## Deviations

- Two merges of main instead of a rebase: a confined lead cannot write `.git`.
- The first land try was refused, and the lead found only then that the branch had been compared with a stale local
  `main`. The merge, the host check and the gate were run again on current main. Lesson: compare with origin.
- `fgos coding verify` ended red on every tree. The lead traced each red outside this change (below); the gate is green.
- 14 of 24 approved runs were used, 5 of 9 writing. Three of the 14 were empty reviews the keeper started
  (`p-lhy2h66e5n`).
- Phase 1's case never reached its verified milestone: its verify hit the 35-minute limit. The host checks stand in.

## Accepted limits

- Raw Git ignores the fgOS lock: a version staged by hand between the check and the index write is replaced in the
  index. The file itself is untouched.
- If `git hash-object` fails on a dirty file, the land refuses with `git-command-failed` before main moves.
- An index write that fails after the push has no test. By reading, the land reports itself delivered with a warning
  and `fgos git recover` finishes it.

## Trunk red met on the way

| Test | Cause | Row |
|---|---|---|
| `backlog_add` title test, `questions_head` ritual test, `supervision_verbs` old mail test | long temp path under `fgos coding verify` | `p-z2tm25dzm5`, `p-phzosj6tal` |
| two `fgos-mailbox` nudge tests; `questions_head` `a_head_sandbox_refuses_questions_when_the_grant_lacks_questions_list` | the same | none names them |
| `kill_append::eight_real_processes_append...` | lock timeout under load | `p-mg74o2g2lf` |
| `seal_cas_race::two_independent_stores...`, `reader_seal_stress::seeded_interleavings_smoke` | pass alone 3 of 3; load is the likely cause | none names them |
| `two_concurrent_lands_into_one_target_serialize` | failed twice in a reviewer's loaded sandbox; green in every other run | none names it |
| `a_missing_or_invalid_machine_id...` | flaky under load | `p-6anwe7dr5x` |

## Left open

- `p-oilzfynt3u`: after a failed local publish, a paths land can answer "nothing to land". Main's own, found in review.
- `p-d77a7ua22o`: an untracked, not ignored `.fgos/` file that a land would add still refuses only after main moved.
- The kept worktree `261223-0541-fast-p-gfclyktgb4-plan` on fg-server2 is no longer needed. It holds uncommitted
  files, so nobody deletes it.
- A lead cannot pass `--note` to `fgos land` or `--resume` to `fgos run`; both are recorded as friction.
