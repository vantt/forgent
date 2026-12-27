# Closing report: confirm the refusal of a pending plan status

Status: final. The owner answered `q-2bc6w2k2fd` on 2026-12-27: accept the exception and close.

## Result

The proof is in `confirm-pending-plan-status-refusal.md`, landed on main at `392dc4eb45` from branch tip `99d6cfeacb`. No code
changed. The closing gate on that tip was green, `noNewRed` true (ticket `c-16245-1798256216798`).

| Criterion | State | Evidence |
|---|---|---|
| 1 [core] | met | owning test green (44 of 44); live check run by the worker and repeated by the lead: `pending` exits 1 with the list and `write "draft"`, `draft` exits 0 |
| 2 [core] | accepted by the owner with one exception (`q-2bc6w2k2fd`) | owning test green (76 of 76); `fgos land` itself refuses no plan for its status word, but the relay in front of a lead's branch land answers `plan-not-found` when that lead's own `plan.md` on main carries an unknown word |
| 3 [core] | met | the report is on main at `392dc4eb45` and names the commit and both results |

The owner accepted criterion 2 as: `fgos land` itself refuses no plan for its status word. No follow-up row was opened.

The exception in criterion 2 was read in the source, not reproduced. The planner, the plan check and the lead's own first
reading all missed it; it came out of checking a reviewer's claim that the same read "never refuses".

## Findings

| Finding | Disposition |
|---|---|
| F1: the report said consent never refuses a land | accepted, corrected in `99d6cfeacb`, independently rechecked |
| F2: the report missed the head relay's status reads | accepted, corrected and rechecked; the reviewer's sentence "never refuses" was rejected as false |

## Deviations

- The branch was not rebased: a confined lead cannot write `.git`. Main moved in mailbox and terminal code and one match
  arm of `supervision.rs`; none of it is code the report cites, and no path overlaps.
- The case `wf-run-1798255433499-9fdd1764` did not reach `child-verified`, because the lead's door does not forward
  `--verify`; its gate refused `entry-milestone-unmet`. The closing gate is the proof instead.
- `fgos coding verify` failed before any check ran (`c-16243-1798256216688`): the worktree has no `.fgos` directory and the
  lead's door refuses `--dir`. The closing gate ran its tests, authority and format checks on the same tip; the plan check
  was run by hand and passed; the citation check was not run, as it does not scan the one changed file.
- The recheck ran outside the case, as a read-only run may: the case had no deviation left.
