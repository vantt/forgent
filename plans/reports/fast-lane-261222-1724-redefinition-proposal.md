# Proposal: redefine the fast lane

## What "fast" means

One command takes a small row to main: at most 20 minutes, no owner question, no head session to watch.
It either lands, or it stops with one line saying why and gives the row back. It never parks and waits.

## Steps

| Step | Today | Proposed | What protects quality |
|---|---|---|---|
| Admission | checks area; size is found out later | refuse at once: no Done-when, guarded path, too many files | same limits, applied earlier |
| Lead head session | starts, reads doctrine, drives | dropped: the host chains the steps | nothing lost |
| judge-ambiguity | run | dropped | admission needs Done-when |
| Plan validation | separate runs (11 min in the trial) | merged into the worker brief: check assumptions first, stop if false | one independent reader fewer before code; diff review stays |
| Workflow case | opened, not required to land | dropped; the run ceiling is a host counter | the ceiling stays |
| Implement | 1 worker | unchanged | |
| Review | 1 independent reviewer | unchanged, mandatory | |
| Verify | by hand in the sandbox, hand-built baseline | one host run outside the sandbox; baseline reds cached per trunk commit | same "no new red" rule, no hand work |
| Land and close | separate calls, report written by hand | one call lands, closes the plan and row, writes the report from run records | |
| Merge consent | gate asks on a risky diff | such a row leaves the lane at admission or before land | gate unchanged |

## Evidence

Trial `p-hajxjxbhzu`, 2026-12-22: about 45 minutes, about 15 of them the fix, about 23 validation and verification,
about 5 out-of-process runs, 5 commits. The case never reached `child-verified` and the change landed anyway.
21 fast plans since 2026-12-20: 10 done, 9 withdrawn, 2 running. Most stalls waited on the owner or on machinery.
Minutes come from tool-call timestamps (about 1 minute of error per step); old plans were read by status, commits
and reports only.

## Before it can work

1. Trunk red is fixed. In a worktree the trial measured 27 red Rust tests in `fgos` and 13 red Node tests before any
   change. While that stands, every run has to compare against a baseline.
2. Confirm that the existing `fgos run` door can carry implement plus review without a head; reuse it, add no second
   runner.
3. Verification must not move back into the land door: plan 261215-1220 made land a transaction with no gate. The
   fast-lane command runs verify, then calls land.

## Risk

The one real loss is the independent reading before code is written. It is bounded by the file limit and the diff
review. The case-frame approval the owner gave (q-wwwuhluzns) becomes a host counter and no longer a case.
