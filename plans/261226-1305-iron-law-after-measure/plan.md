---
contract: plan-v1
title: "Record what 80 commits after the Iron Law refusal left the land show, and close the row"
status: draft
base: 5de009136380389d170e666c6139edee9da02db0
blockedBy: []
footprint:
  - plans/261226-1305-iron-law-after-measure/**
  - plans/261218-1217-iron-law-refusal-from-facts/reports/measure-261226-1305-iron-law-after.md
source:
  - plans/discussions/ds-kzmehkk7ru-discover-p-cxqcfeuzog/DISCUSSION.md
  - p-cxqcfeuzog
created: 2026-12-26
---

# Record what 80 commits after the Iron Law refusal left the land show, and close the row

Mode: tiny

## Outcome

`fgos land` puts finished work on `main`. Until 2026-12-18 it refused a change to certain core files, the
`iron-law` class, unless the caller typed a flag saying a failing test came first. Plan
`261218-1217-iron-law-refusal-from-facts` removed that refusal, and left one criterion (its number 6) that only
real use after the release could prove. After this plan a report beside the earlier measure states what the first 80
commits showed, and row `p-cxqcfeuzog` closes as done. No product code changes.

## Acceptance criteria

1. [core] `plans/261218-1217-iron-law-refusal-from-facts/reports/measure-261226-1305-iron-law-after.md` is on `main`.
   It names the window (first and last commit, start instant, and how the start was found), the share of its 80 commits
   that touch the former `iron-law` class, and the share refused `iron-law-unacknowledged` (expected 0) (D1, D2, D5).
2. [core] The report states that merge consent was left as it was, in the sense of D3: the class is still `risk: high`
   with the same paths, and the removal did not touch the code that decides consent. It compares no ask rate.
3. [core] The report has one row per implement hand-back note of the plans that turned done in the window, saying
   whether the note holds a failing line from before the change and a passing line from after it, with the line quoted
   (D4). A plan that left no note is named as such.
4. [core] A refusal found inside the window means the row's Done when is not met: the plan is not set done and the row
   stays open. Missing failing or passing lines are a result to report, not a failure of this plan.

## Non-goals

- Changing the land, merge consent, the implement skill or any hand-back note.
- Comparing how often merge consent asks before and after (D3).
- Recording refusals durably (D5 takes the transcripts as they are).

## Approach

`measure-iron-law-after.py` in this directory repeats the method of
`reports/measure-261218-1217-iron-law-before.md` of the earlier plan. The lead runs it, reads the few places it names,
and writes the report. It reads only, and took 10 seconds on fg-server2.

**The window is fixed here, before the run (D2).** The first release without the refusal reached fg-server2 on
2026-12-19 at 03:43:59 +07 (creation time of release `sha256:90760d011475…` in the machine's release store); the
first ticket naming it is from 03:44:57. `main` stood at `36251d5623` then. The window is the next 80 first-parent
commits: `974ceacf93` to `9cffdbd51e`, 2026-12-19 03:45 to 22:27 +07.

**Those commits are not on today's first-parent chain.** The merge `ad6fed14d1` (2026-12-20) has the macOS branch as
its first parent and the `main` of that moment as its second, so a plain `git log --first-parent main` today skips
every land of 19 December, and even `bf94bbff0a`. The script walks the chain `main` had then, from
`ad6fed14d1^2`. It also prints the class share for the first 80 commits of today's chain after that merge, so a
reader who counts the plain way finds the number too.

**How a refusal is looked for.** Nothing records one (D5). The script searches the transcripts under
`.fgos/assignments` and `.fgos/runtime`, leaving out build trees, and sorts each file holding the code by when it was
written. A person reads those written inside the window: quoting the code is not being refused. As a second, independent
proof it looks for the code inside the binaries of the releases that ran the window's lands.

Rejected: counting on today's chain only, because it starts a day later and misses the lands right after the
activation. Rejected: waiting for 80 new commits, because D2 fixes the first 80.

| Component | Risk | Proof |
|---|---|---|
| finding the start and the chain | low | both are named commits; the reflog of `main` on fg-server2 agrees |
| a refusal on another machine | low, stated in the report | its transcripts are not here; a release built from this code has no such refusal |

impact-analysis: not needed, no symbol changes.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| None; the measured behaviour belongs to the land | `land` | one script kept with this plan, not shipped |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Measure and record](phase-01-measure-and-record.md) | - | plans/261226-1305-iron-law-after-measure/**, plans/261218-1217-iron-law-refusal-from-facts/reports/measure-261226-1305-iron-law-after.md | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the report | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase and one land: there is one measurement and one report.

## Owner questions

None yet; the approval question follows the reality check.

## Reality check

Pending: a fresh reader checks the landed draft.

## Risks and rollback

- The transcripts and release binaries are files of one machine, fg-server2. On another machine the script finds no
  tickets, and the phase says to stop.
- Old transcripts may be cleaned up before the lead runs; the report states how many files were searched, and the
  binary proof does not depend on them.
- Rollback: `git revert` of the report's land commit.

## Facts

Checked on fg-server2 on 2026-12-26 with `measure-iron-law-after.py`:

- 1 of the 80 commits touches the class (1.2 percent; the earlier measure had 9.3): `326eaa4931`, a branch merge that
  carries a test of the same crate. On today's chain it is 3 of 80.
- 16 land tickets fall in the window and all exited 0. Neither of the two releases that ran them holds the refusal code
  in its binary.
- 62,148 transcript files searched. One file from inside the window holds the code: a supervisor session quoting the
  changelog line that announces the removal. One undated file is from 26 December and quotes a spec. So 0 refusals.
- The class is `risk: high` with the same paths before the removal and at the end of the window. Of the human-gate
  crate's sources the removal changed only `risk.rs`, not `decide.rs`.
- Four plans turned done in the window. Two left nine closing notes on `main`; the two fast-lane plans left none.
