---
contract: plan-v1
title: "fgos watcher tune --dir is documented and proven for callers outside the project, and the cage refusal is stated"
status: draft
blockedBy: []
source:
  - p-y73mdm6bb5
footprint:
  - apps/fgos/tests/supervision_verbs.rs
  - packages/host-runtime/contracts/command-manifest.json
  - core/watcher/README.md
  - docs/platform/supervision/spec.md
  - plans/261220-1401-orchestration-reacts-faster/phase-08-review-seat-and-review-due.md
  - changelog.d/261221-0920-watcher-tune-dir.md
  - plans/261221-0920-watcher-tune-dir-outside-cage/**
created: 2026-12-21
---

# fgos watcher tune --dir is documented and proven for callers outside the project, and the cage refusal is stated

## Outcome

`fgos watcher tune --dir <root>` already works outside a cage; this plan proves it in the owning test and says in the manifest, the watcher README and the supervision spec that outside a cage one passes `--dir` and inside a cage the cage fixes the project (`--dir` stays refused, edit the worktree's `.fgos/config.yaml`). Owner approved option A on 2026-12-21; no behaviour change, no trust-boundary change.

## Acceptance criteria

1. [core] The owning test `a_tuned_watcher_setting_lands_in_the_project_config_inside_the_schema_bounds` tunes from outside the project with `--dir` and the setting lands in that project's config.
2. [core] The command manifest has a `--dir` example for `tune`; `core/watcher/README.md` and the `tune` row of `docs/platform/supervision/spec.md` carry the outside-cage / inside-cage line.
3. [core] Phase 08 of plan `261220-1401-orchestration-reacts-faster` no longer tells a lead to use `tune` with `--dir` inside a cage.
4. [core] A `changelog.d` fragment exists.

## Non-goals

- Widening `--dir` inside a cage (a trust-boundary change the owner did not approve).
- Any new component, door, contract or config key.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| none | `supervision` | docs and proof only: modifies existing text and one existing test in area `supervision` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Prove and document tune --dir](phase-01-tune-dir.md) | - | `apps/fgos/tests/supervision_verbs.rs`, `packages/host-runtime/contracts/command-manifest.json`, `core/watcher/README.md`, `docs/platform/supervision/spec.md`, `plans/261220-1401-orchestration-reacts-faster/phase-08-review-seat-and-review-due.md`, `changelog.d/261221-0920-watcher-tune-dir.md` | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase: a test extension and five text edits that stand or fall together; reverse path is one revert.

## Owner questions

None.

## Risks and rollback

- Risk: none to behaviour; the code is unchanged.
- Rollback: revert the single land commit.
