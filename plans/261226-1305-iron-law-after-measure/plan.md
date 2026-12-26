---
contract: plan-v1
title: "Record what 80 commits after the Iron Law refusal left the land show, and close the row"
status: running
lead: head:lead-forgent-261226-1305-iron-l-882dc
host: fg-server-sqs7es
base: da849518baf0ce26c4d4676537d7337f4e51c05e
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
   The refusal share rests on the records of both machines, fg-server2 and fg-server.
2. [core] The report shows that merge consent was left as it was, in the sense of D3: the class is still `risk: high`
   with the same paths, and the removal took out only Iron Law lines, leaving the merge-consent call and the risk
   calculation as they were. It compares no ask rate.
3. [core] The report has one row per phase of the plans that turned done in the window. The row names the implement
   hand-back note, or says there is none, and says whether the note holds a failing line from before the change and a
   passing line from after it, with the line quoted (D4).
4. [core] A refusal by a release without the refusal code, or missing records on fg-server, means the row's Done when is
   not met: the plan is not set done and the row stays open. Missing failing or passing lines are a result to report,
   not a failure of this plan.

## Non-goals

- Changing the land, merge consent, the implement skill or any hand-back note.
- Comparing how often merge consent asks before and after (D3).

## Approach

`measure-iron-law-after.py` in this directory repeats the method of
`reports/measure-261218-1217-iron-law-before.md` of the earlier plan. It only reads, and takes under a minute.

**It runs on two machines.** Each keeps only its own records, and the one commit of the window that touches the class,
`326eaa4931`, belongs to a plan pinned to fg-server. The run on fg-server2 is done and kept in
`reports/measure-fg-server2.txt`. The lead runs the script on fg-server and writes the report from both. So this plan
must run on fg-server (`fg-server-sqs7es`): the approval question says so, and the planner writes the pin after
`Approve`.

**The window is fixed here, before the run (D2).** fg-server2 completed the activation of its first release without the
refusal, `sha256:90760d011475…`, on 2026-12-19 at 03:44:56 +07 (its install record
`~/.local/state/fgos/installs/act_000001a28ae5b80b.json`). `main` stood at `36251d5623` then. The window is the next 80
first-parent commits: `974ceacf93` to `9cffdbd51e`, 2026-12-19 03:45 to 22:27 +07. fg-server's own activation is read
there. A refusal by a release that still held the code came before that machine's activation, so it is reported apart
and does not count against the removal.

**Those commits are not on today's first-parent chain.** The merge `ad6fed14d1` (2026-12-20) has the macOS branch as
its first parent and the `main` of that moment as its second, so a plain `git log --first-parent main` today skips
every land of 19 December, and even `bf94bbff0a`. The script walks the chain `main` had then, from `ad6fed14d1^2`. It
also prints the class share for the first 80 commits of today's chain from that merge on, for a reader who counts the
plain way.

**How a refusal is looked for.** The transcripts are searched as D5 says; a person reads each file written inside the
window, because quoting the code is not being refused. D5 rests on refusals not being recorded. They are: a land
attempt leaves a `fgos.land.attempt` record whose outcome is the refusal code. The script reads those too, and checks
the binaries of the releases that ran the lands. This adds evidence to D5 and replaces none.

Rejected: counting on today's chain only, because it starts a day later and misses the lands right after the
activation. Rejected: waiting for 80 new commits, because D2 fixes the first 80. Rejected: reporting fg-server2 alone,
because the only land that could have met the refusal was made elsewhere.

| Component | Risk | Proof |
|---|---|---|
| finding the start and the chain | low | install record, reflog of `main` on fg-server2, named commits |
| fg-server no longer holds its records of 19 December | medium | the lead's run; criterion 4 says what follows |

impact-analysis: not needed, no symbol changes.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| None; the measured behaviour belongs to the land | `land` | one script kept with this plan, not shipped |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Measure and record](phase-01-measure-and-record.md) | - | plans/261226-1305-iron-law-after-measure/**, plans/261218-1217-iron-law-refusal-from-facts/reports/measure-261226-1305-iron-law-after.md | 1 | parked |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <path> | lead |
| land the report | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase and one land: the fg-server2 half is already measured, and one report joins both.

## Owner questions

None yet; the approval question follows the reality check.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and wrote no file.
Worst case: as first drafted, the report would have said 0 refused while the only land that could have been refused was
made on fg-server, unchecked. As corrected, the worst case is that fg-server no longer holds its records; the plan then
stays open instead of closing the row on half the evidence.
Not checked: anything on fg-server, including which release it ran on 19 December; transcripts deleted since; a run in a
lead's own sandbox (the script ran in a planner's); the full text of the hand-back notes. The reader did not read the
corrected text again.

| finding | disposition |
|---|---|
| The only land that touches the class was made on fg-server, and the proof covered fg-server2 only | accepted: the plan runs on fg-server and uses both machines' records, and criterion 4 keeps the row open without them |
| Notes were found by file name: phase 3's progress note, with the clearest failing line, was missed, and one fast-lane plan was wrongly said to have no report | accepted: the script lists every report, criterion 3 asks for one row per phase, Facts corrected |
| The start instant was the staging of the release, not its activation | accepted: the install record is cited and the script prints activations; the window does not change |
| Criterion 2 said the removal did not touch the consent code, but it edited `land_consent` and `risk_of` | accepted: criterion 2 and Facts say what was removed, and the script names both files |
| The row's own verify command passes on any report that holds the code, even with refusals | accepted: this plan's Verify is the check; it wants 0 of 80 and both machines |
| The script counts 6 merges and 13 linear commits in the earlier window, where the earlier report says 7 and 12 | rejected: the totals, 19 of 204 and 17 with a test, are the same, and no criterion uses the split |

## Risks and rollback

- fg-server may have cleaned up its records of 19 December. The lead then lands what it found, leaves the row open and
  tells the supervisor.
- Rollback: `git revert` of the report's land commit.

## Facts

From `reports/measure-fg-server2.txt`, run on fg-server2 on 2026-12-26:

- 1 of the 80 commits touches the class (1.2 percent; the earlier measure had 9.3): `326eaa4931`, a branch merge that
  carries a test of the same crate. On today's chain it is 3 of 80.
- 29 land attempts were recorded in the window. None was refused `iron-law-unacknowledged`; five were refused
  `merge-consent-missing`, so refusals do reach these records. The branch of `326eaa4931` is not among them.
- 62,150 transcript files searched. One file from inside the window holds the code: a supervisor session quoting the
  changelog line that announces the removal. One undated file is from 26 December and quotes a spec.
- 16 land tickets fall in the window, and neither release that ran them holds the refusal code in its binary.
- The class is `risk: high` with the same paths before the removal and at the end of the window. The removal changed
  `risk.rs` and `apps/fgos/src/wiring/human_gate.rs`, and took out only Iron Law lines.
- Four plans turned done in the window; `261219-1634-fast-p-7t2jdbzscj` left no report on `main`.
