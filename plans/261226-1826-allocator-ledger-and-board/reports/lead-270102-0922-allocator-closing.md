# Closing report: one allocator, one ledger, one board

The allocator is on main in `53380dbda8` (2027-01-02 09:18). It is not released yet: `release.apply` is still unset, and only
fg-server2 runs it, from the rehearsal build of `2c1d073764`.

## Acceptance criteria

| Criteria | State | Evidence |
|---|---|---|
| 1 to 6, 9 to 35 | met | every test named in `phase-16-261227-2300-criteria.md` passed in the last verify; the one for criterion 27 was renamed in round 2 |
| 7 | met | spec section reviewed, `unit-run-1798714799683-d5eeeb8c` |
| 8 | live, open by design | row `p-wxkooa4iwr`, owner `supervisor` |
| 36 | met | `starts_that_keep_failing_leave_no_claim_on_origin_and_one_that_stood_before_stays` |
| 37 | met | `an_all_parked_running_plan_leaves_the_planner_cap_and_stays_in_every_other_count` |

## Checks before the land

- Merge of main at `79994d7d02`: one conflict, in the doctor contract. Both sides had written 128 doctor rows; the merged count is 129, corrected
  in two documents by the merge worker and in one test by the lead (`8b544dbf60`). Gemini reviewed both with no findings
  (`unit-run-1798853370596-4b1c4a8f`). It could run no test.
- The test run right after the merge was red after 26 minutes, before the count was corrected. Its output was cut, so the failing tests were never read.
- `fgos coding verify` on `8b544dbf60` passed all six checks (ticket c-12666-1798853365307). Rust: 8,009 tests, of which 2 failed first and passed when
  run again alone; both are known and are not touched by this plan (`p-45fna6z7zr`; `p-vlucs47nl5` and `p-o6u7xskhvc`). Node: 1,013 tests, 1,012 passed, 0 failed.
- Main moved by six commits before the land, on no file of this branch, so the verify was not repeated.

## Rehearsal

Stages 0 to 3 passed; the verdicts are in this directory. Not shown by them: that nothing restarted on fg-server, and two real machines on this release together.

## Follow-ups

| Row | What | When |
|---|---|---|
| `p-wxkooa4iwr` | criterion 8, double discoveries over 24 hours | 24 hours after the release is active on both machines; the date on the row, 2027-01-04 09:00, is an estimate |
| `p-ctgrlpfnen` | rehearsal stage 4 on both machines | after that release, and only with the owner's yes |
| `p-6a2zy3fd7z` | the allocator step is often over its 15 s target | open |
| `p-dywwxwbbxj` | a pin that stands only in a plan file is shown badly | open |

`release.apply` was `[fgctl, upgrade]` and goes back now: the owner's session sets it, the supervisor lands it.

## Kept

Detached rehearsal worktrees `allocator-rehearsal-3`, `-4`, `-stage-1` and the directories `/var/tmp/allocator-rehearsal-5` and `-6`, which hold the raw
outputs and the backups. Nobody has deleted them.

## Lessons

- A copy of real data hides what it does not hold: no copy had phases parked on a backlog row, and that was the slowest step on the real machine.
- Two branches that each raise the same count by one merge without a conflict and are wrong. Count again after the merge.
- A plan check must run on the capability the workflow names. Run on another, its worker could not read the task-spec, and the case refused the answer.
