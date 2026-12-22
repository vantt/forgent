---
contract: plan-v1
title: "Live checks of the one-pulse release and the startup-token baseline"
status: draft
blockedBy: []
source:
  - p-st7nyijuwp
  - p-t47by2z34h
footprint:
  - plans/261222-1150-live-checks-and-doc-lines/**
  - plans/261221-1732-startup-tokens-first-turn-metric/reports/baseline-startup-tokens.md
created: 2026-12-22
---

# Live checks of the one-pulse release and the startup-token baseline

## Outcome

Two follow-up rows of two done plans close on evidence from the activated release (`eb6435b106e8`, origin/main `be501de4bf`) on this machine: the pulse unit is live and measured, and the startup-token baseline is written.

## Acceptance criteria

1. [core] `reports/live-pulse-check.md` shows the unit enabled, the three old units gone, `KillMode=process` keeping a started head alive, runs recorded at about 60 s and the measured pulse spacing (p-st7nyijuwp).
2. [core] `plans/261221-1732-startup-tokens-first-turn-metric/reports/baseline-startup-tokens.md` has the per-persona table, the estimate and remainder, the cache split and the match-rule counts (p-t47by2z34h).
3. [debt-ok] The doc lines of `cleanup.ttlDays`, `watcher.actions` and `watcher.defaultAction` (rows p-ec3huxnfpq, p-yqxyjvap2v) were tried and not landed: the commit hook runs the installed `fgos config check`, which compares `.fgos/config.yaml` with the INSTALLED standard, so a changed line is refused until a release carries the new wording, and the repo test `committed-config-render` fails the other order. Both rows stay open with that finding.

## Non-goals

- Changing any default or behaviour; the detection-to-action lag on the live release (not measured, see the report).

## Authority map

No new thing: two reports only.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Live pulse check and baseline report](phase-01-live-checks-and-doc-lines.md) | - | the two reports | 1 | draft |

## Risks and rollback

Two reports only; no behaviour changes. Rollback: revert the land commit.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the change | git push origin HEAD:main | owner-directed session |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase; the live evidence was gathered on the activated release on this machine, then the change landed once.

## Owner questions

None.
