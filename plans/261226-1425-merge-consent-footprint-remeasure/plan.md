---
contract: plan-v1
title: "Record how often merges of high-risk paths still ask the owner since the plan-footprint grant went live, and close the row"
status: draft
base: a73f6c9294a6edff5dc5b7c800d79746706d54ba
blockedBy: []
footprint:
  - plans/261226-1425-merge-consent-footprint-remeasure/**
  - plans/261218-1049-merge-consent-plan-footprint/reports/remeasure-merge-consent-80-commits.md
source:
  - plans/discussions/ds-4ovm2ctfy2-discover-p-ieorhtfdmv/DISCUSSION.md
  - p-ieorhtfdmv
created: 2026-12-26
---

# Record how often merges of high-risk paths still ask the owner since the plan-footprint grant went live, and close the row

Mode: tiny

## Outcome

`fgos land` puts finished work on `main`. It asks the owner first when the work touches high-risk paths, unless an
admitted plan already listed those paths; then it lands by itself and records the reason `approved-scope`. Plan
`261218-1049-merge-consent-plan-footprint` built that exception and left one criterion open (its criterion 5): measure
again on the next 80 commits after a release with it is active. After this plan that measurement is a report on `main`
and row `p-ieorhtfdmv` closes as done. No product code changes.

## Acceptance criteria

1. [core] `plans/261218-1049-merge-consent-plan-footprint/reports/remeasure-merge-consent-80-commits.md` is on `main`
   (D3). It names the window (D1) and gives the number of high commits among its 80 non-merge commits beside the 20 of 80
   measured before (D2).
2. [core] The report says how many of the lands of those commits asked the owner, how many ran under `approved-scope`, and
   how many of the commits have no consent record, which it does not count as either (D2).
3. [debt-ok] The report quotes the answer of `fgos doc locate --draft 'merge consent plan footprint'` and says whether it
   returns `docs/platform/human-gate/spec.md` (the row's Notes, not its Done when).

## Non-goals

- Changing when a merge asks, or lowering the number that ask.
- Finding out how the commits with no consent record reached `main`.
- Waiting for new commits: the window is already past.

## Approach

The 80 commits landed on 2026-12-18 and 2026-12-19, and every consent is kept in the gate's event record, which both
machines share. So the measurement needs no waiting: `measure-merge-consent.py` in this directory reads the records, and
the lead runs it and writes the report. The row names the supervisor as the one who measures; a lead does it here, because
a row closes only through a plan and a lead runs plans.

**The window is fixed here, before the run** (D1). It starts on 2026-12-18 at 20:44:00 UTC, when fg-server2 first activated
a release whose program contains the change. The script holds the two commits that bound the 80, so it gives the same
window on any machine. A commit is high when it writes a path that `fgos gate risk` calls high, the rule of the
before-measure: replayed on the 80 commits before 2026-12-18 10:18 +07, the script gives the same 20 commits and 28 files.

A land's consent is found by the branch name of its land merge. Commits that reached `main` without a land merge have no
such name and are reported as "no record", never as "did not ask".

Rejected: the window from the latest activation (D1 rules it out). Rejected: reporting only the window. It holds no
`approved-scope` land at all, so the script also counts every high merge consent since the activation; the report gives
that as a second, separate number.

| Component | Risk | Proof |
|---|---|---|
| reading the records | low, read only | the script ran in a planner's sandbox in 14 s, see Facts |

impact-analysis: not needed, no symbol changes.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| None; the measured behaviour belongs to the human gate | `human-gate` | one script kept with this plan, not shipped |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Measure and record](phase-01-measure-and-record.md) | - | plans/261226-1425-merge-consent-footprint-remeasure/**, plans/261218-1049-merge-consent-plan-footprint/reports/remeasure-merge-consent-80-commits.md | 1 | draft |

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
One phase and one land: there is one measurement and one report.

## Owner questions

None yet; the approval question follows the reality check.

## Risks and rollback

- The result does not flatter the change: no land in the window used `approved-scope`. The row asks for the measurement,
  not for a target, so it still closes.
- fg-server activated the change later than fg-server2, so lands made there early in the window still ran the old rule.
- The document search may still find no index when the lead runs it. Criterion 3 is then named as debt with a new
  backlog row, and the plan still closes.
- Rollback: `git revert` of the report's land commit.

## Facts

Checked on fg-server2 on 2026-12-26 with `measure-merge-consent.py`:

- In the window 13 of 80 commits are high (before: 20 of 80). They touch 6 high files (before: 28).
- Three of the 13 came by a land, and all three lands asked the owner: `fix/propose-test-scan-expansion`,
  `fix/census-regen` and `fix/p-7t2jdbzscj-trust-main-checkout`. None ran under `approved-scope`.
- The other 10 reached `main` without a land merge and have no consent record. fg-server2 recorded no land attempt for
  them.
- From the activation to 2026-12-26 07:25 UTC, 39 high merge consents came from the owner (33 branches) and 14 came from
  `approved-scope` (10 branches). The first `approved-scope` is from 2026-12-22 17:25 UTC.
- The release activated on fg-server2 before this one (`sha256:a664b01b…`, v0.2.0-rc.45) does not contain the text
  `approved-scope:`; the one activated at 20:44:00 UTC (`sha256:90760d01…`, a local build) does.
- `fgos doc locate` answers `partial: index broken` in a planner's sandbox: the index directory it now uses,
  `.fgos/runtime/search-spaces/doc-locate`, does not exist yet, and the sandbox cannot create it. No row of the head
  permission table runs the command outside the sandbox. Once any session outside a sandbox has run it, a head may be
  able to read the index; that is not checked.
