---
contract: plan-v1
title: "Measure again, on real verify runs, the land-gate failure causes that plan 1525 fixed, and close the row"
status: draft
base: 13a29414d52e1ebc0295409dca1e26fa55024e0a
blockedBy: []
footprint:
  - plans/261226-1819-land-gate-causes-live-remeasure/**
  - plans/261218-1525-land-gate-failure-causes/reports/remeasure-live.md
source:
  - plans/discussions/ds-xxwsgasqkm-discover-p-ro7m75gfcx/DISCUSSION.md
  - p-ro7m75gfcx
created: 2026-12-26
---

# Measure again, on real verify runs, the land-gate failure causes that plan 1525 fixed, and close the row

Mode: tiny

## Outcome

Before a branch lands, `fgos coding verify` runs its tests. Plan `261218-1525-land-gate-failure-causes` fixed three
reasons why those tests failed without the branch being at fault: "text file busy", a test directory removed by another
test (`mailbox_body`), and a native addon replaced while it was loading (the digest race). Its criterion 6 asks for a
second measurement after a week of real runs. After this plan that measurement is a report on `main`, it names what still
fails and who owns it, and row `p-ro7m75gfcx` closes as done. No product code changes (D4).

## Acceptance criteria

1. [core] `plans/261218-1525-land-gate-failure-causes/reports/remeasure-live.md` is on `main`. It holds the whole output
   of `measure-land-gate-causes.py`, run on fg-server, the machine of the baseline: the verify records since the fixes
   landed (count, total and ratio) and the two friction classes, each beside its baseline (D1, D2, D3).
2. [core] The report gives every record that is red at `tests` one class: its failing tests pass alone, they fail alone
   too, or it cannot be classified, and why (D3).
3. [core] The report says for each of the three fixed causes whether it was seen again, and in how many logs it looked.
4. [core] The report answers each of the three conditions of the row (red at tests, `test-flake-under-load`,
   `verify-addon-digest-race`) with "below the baseline" or "not below", and names what is left with its owner, a backlog
   row (D4).

## Non-goals

- Fixing any test, or changing what a verify records.
- Running failing tests again to classify an old record; the test runner already did that and kept the answer.
- Adding the numbers of two machines together.

## Approach

`measure-land-gate-causes.py` in this directory reads what the machine already keeps, and the lead runs it and writes the
report. It takes a few seconds and writes nothing.

**The machine is fg-server.** Verify records and friction stay on the machine that made them. The baseline (8 records, 2
and 1 friction) was measured on fg-server. fg-server2 has never recorded either friction class, so its 0 proves nothing.
The numbers of fg-server2 are already taken, in `reports/fg-server2.txt`, and go into the report as a second sample.

**The window opens at the last fix**, commit `90c20c1c6e`, 2026-12-18 21:25 UTC, which is 2026-12-19 04:25 local (D2). It
closes when the lead runs the script. For each red record the script also says whether its commit contains that fix.

**"Passes alone" is read, not judged.** `fgos coding test run` runs failing tests once more, alone, and keeps the result
in `.fgos/runtime/test-affected-runs.jsonl`. The script finds the line of each red record by its commit. It says "cannot
tell" where nothing was rerun: the code did not compile, the run was stopped, more than 10 targets failed, or the run is
older than the rerun of Rust tests (`35f0524e58`, 2026-12-25).

Rejected: measuring on fg-server2 only, because the friction half of the row would be empty. Rejected: "a later run of the
branch was green" as the sign of a flake, because the branch usually changed in between.

| Component | Risk | Proof |
|---|---|---|
| reading the records | low, read only | the script ran in a planner's sandbox on fg-server2, see Facts |

impact-analysis: not needed, no symbol changes.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| None; the friction that is read belongs to `observe` | `observe` | one script kept with this plan, not shipped |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Measure and record](phase-01-measure-and-record.md) | - | plans/261226-1819-land-gate-causes-live-remeasure/**, plans/261218-1525-land-gate-failure-causes/reports/remeasure-live.md | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <path> | lead |
| land the report | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| The plan is pinned to fg-server; the discussion fixes the baseline but does not name its machine | the approval question |

### Split
One phase and one land: there is one measurement and one report.

## Owner questions

None yet; the approval question follows the reality check.

## Reality check

Pending: a fresh reader checks the landed draft.

## Risks and rollback

- "Red at tests" may well not be below 5: fg-server2 alone has 19. The row still closes, because its Done when accepts a
  report that names what is left and why.
- A lower count of flakes is not all due to the fixes. Since 2026-12-25 a Rust test that fails once and passes alone no
  longer makes a verify red. The report says so and gives the script's count of verifies that were green only for that
  reason.
- A second verify of the same tree, base and checks replaces the first record, so some reds are missing. The baseline
  has the same gap.
- Rollback: `git revert` of the report's land commit.

## Facts

Checked on 2026-12-26:

- The baseline is fg-server's: plan 1525 was closed by a session of fg-server, and fg-server2 has no verify record older
  than 2026-12-19 16:18 UTC. fg-server is running: its presence on origin was renewed at 11:13 UTC.
- fg-server2, from the script (`reports/fg-server2.txt`): 38 records, 18 green, 19 red at tests (50%; the baseline has 5
  of 8, 62%), 1 red elsewhere. Of the 19, none passes alone, 13 fail alone too, 6 cannot be classified. One verify was
  green only because of the rerun.
- None of the three fixed causes appears in the 9 verify logs kept there. Logs exist only for verifies that a confined
  head asked for.
- 5 of the 19 have the same tests failing (`backlog_add`, `questions_head`, `supervision_verbs`), because the path of the
  test directory grew too long. Row `p-z2tm25dzm5` owns that and its plan `261226-1646-fast-p-z2tm25dzm5` is ready.
