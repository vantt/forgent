---
contract: plan-v1
title: "The config doc lines of cleanup.ttlDays, watcher.actions and watcher.defaultAction say the keeper acts, landed without a release loop"
status: draft
blockedBy: []
source:
  - p-ec3huxnfpq
  - p-yqxyjvap2v
footprint:
  - plans/261222-1215-config-doc-lines-say-the-keeper-acts/**
  - core/config-standard/cleanup.yaml
  - core/config-standard/watcher.yaml
  - core/config-schema/cleanup.schema.yaml
  - core/config-schema/watcher.schema.yaml
  - .fgos/config.yaml
  - changelog.d/261222-1215-config-doc-lines-say-the-keeper-acts.md
created: 2026-12-22
---

# The config doc lines say the keeper acts, landed without a release loop

## Outcome

The standard and the schema describe `cleanup.ttlDays`, `watcher.actions` and `watcher.defaultAction` as the one-pulse design works: the keeper acts, the watcher only detects. The project config copy of those two doc lines is left out for now and re-added by `fgos config refresh-docs` after the next release (row opened for that step).

## Acceptance criteria

1. [core] The three description lines in `core/config-standard/*.yaml` and `core/config-schema/*.schema.yaml` carry the new wording.
2. [core] `fgos config check` answers no `fail` on the installed host (the commit hook's judge) and on the tree host; the only new findings are two `config-comment-missing-doc` warnings (measured, see `reports/loop-analysis.md`).
3. [debt-ok] The two project doc lines are re-added by `fgos config refresh-docs` once a release carrying this wording is active; the follow-up row names the step. `test/config/committed-config-render.test.mjs` was not run (no activated git addon on the dev host): its row `config-doc-drift` is the one the tree-host check reports clean.

## Non-goals

- Changing any default or behaviour.

## Authority map

No new thing: documentation lines only.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Change the wording and leave the project copy out](phase-01-wording.md) | - | the files above | 1 | draft |

## Risks and rollback

Two config doc lines are absent from `.fgos/config.yaml` until the follow-up; the check reports them as warnings only. Rollback: revert the land commit.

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
One phase now; the refresh-docs step needs a release between and is a separate row.

## Owner questions

None.
