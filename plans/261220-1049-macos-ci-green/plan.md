---
contract: plan-v1
title: "macOS CI goes green and blocks the release like Linux"
status: draft
priority: P1
blockedBy: []
footprint:
  - plans/261220-1049-macos-ci-green/**
  - test/cli/fgos-workflow-propose.test.mjs
  - test/scripts/run-tests.test.mjs
  - test/helpers/macos-gaps.mjs
  - test/helpers/macos-gaps.test.mjs
  - apps/fgos/**
  - packages/mailbox/**
  - packages/execution-engine/**
  - packages/run-supervisor/**
  - packages/distribution/**
  - packages/workflow/**
  - .github/workflows/ci.yml
  - .github/workflows/release.yml
  - docs/platform/packaging-distribution/spec.md
  - changelog.d/261220-1049-macos-ci-green.md
source:
  - p-4fcsepfdom
  - p-hjqlw76umc
  - p-kvujumakn7
created: 2026-12-20
---

# macOS CI goes green and blocks the release like Linux

## Outcome

The macOS legs of `ci.yml` run every workspace crate and the whole `npm test` suite with no failure, and the
`Release` workflow treats a red macOS leg as it treats a red Linux leg. Today macOS is advisory: the owner's target is a
GitHub release CI that is green on Linux, Windows and macOS. This plan delivers the macOS third; Windows is a separate plan.

## Facts this plan rests on

| Fact | Evidence |
|---|---|
| On main at df71b04917 the macOS `npm test` ran 1530 tests: 1401 pass, 2 fail, and the run ends with a leftover temp directory `left-by-a-killed-file*`. | CI run 50569004876, job `cross-os (macos-latest)`, row p-4fcsepfdom |
| One of the two failures (`fgos-shell-integration` no-install case) was a Homebrew `PATH` problem and is fixed on main (ec189162b8). The other is `test/cli/fgos-workflow-propose.test.mjs`: the case refuses a dispatch with `entry-milestone-unmet: decisions-locked is not reached`; the test started running on macOS when its `git-wal` gap was lifted. | same job log |
| Crates still left out of the macOS `cargo test` leg: `fgos` (60 tests), `fgos-mailbox` (66), `fgos-execution-engine` (5), `fgos-run-supervisor` (46), `fgos-distribution` (not stable), `fgos-workflow`. | `.github/workflows/ci.yml` `cross-os-macos`, rows p-hjqlw76umc and p-kvujumakn7 |
| `Release` reads macOS as advisory: only the non-Windows, non-macOS jobs decide. | `.github/workflows/release.yml` (the `is_macos` filter) |
| The Event Store `publication-borrow-unavailable` flake on macOS is unproven. | row p-f2bllhvhxm |

No macOS answer can be known on this Linux machine, so each phase ends with a push and a read of the macOS job.

## Acceptance criteria

1. [core] `npm test` on `macos-latest` reports 0 failures and no leftover temp directory. A case that cannot pass there for a
   cause outside this plan is named in `test/helpers/macos-gaps.mjs` with the cause and a row.
2. [core] The macOS `cargo test` leg excludes no crate that Linux runs, or each remaining exclusion names the cause and a
   row in the comment above the list.
3. [core] `Release` fails when a macOS leg is red. Proven by reading the workflow logic against a red and a green run of
   the `release.yml` gate step.
4. [debt-ok] The Event Store flake (p-f2bllhvhxm) is either reproduced and fixed or recorded with its measured rate.
5. [core] Linux is unchanged: `cargo test` for the touched crates and the Linux CI shards stay green.

## Non-goals

- Windows. Its `npm test` reds are in p-255ethjzzt and p-uaodratg6d and need their own plan.
- APFS power-loss proof of the Event Store.
- New macOS features.

## Authority map

No new component, door or contract: the plan fixes tests and crates in place and edits two workflow files.

## Risks and rollback

Binding macOS to the release makes a flaky macOS job block a release. Phase 4 therefore binds only after the legs have
run green, and one commit reverts the binding. The crate fixes in phases 2 and 3 are separate commits, so one reverts alone.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Clear the macOS npm test failures](phase-01-macos-npm-test.md) | - | test/cli/fgos-workflow-propose.test.mjs, test/scripts/run-tests.test.mjs, test/helpers/macos-gaps.mjs, test/helpers/macos-gaps.test.mjs | 1 | draft |
| 2 | [Bring the mailbox, execution-engine and run-supervisor crates back to macOS](phase-02-macos-crates-a.md) | - | packages/mailbox/**, packages/execution-engine/**, packages/run-supervisor/** | 1 | draft |
| 3 | [Bring fgos, distribution and workflow back to macOS](phase-03-macos-crates-b.md) | 2 | apps/fgos/**, packages/distribution/**, packages/workflow/** | 2 | draft |
| 4 | [Make macOS bind the release and close](phase-04-macos-binds-release.md) | 1, 3 | .github/workflows/ci.yml, .github/workflows/release.yml, docs/platform/packaging-distribution/spec.md, changelog.d/261220-1049-macos-ci-green.md | 3 | draft |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the plan branch | fgos land macos-ci-green/plan | lead |

The macOS runs start by themselves on push, so no host step dispatches them.

### Cleanup

Standing rule.

### Beyond the rule

None.

### Split

Phases 1 and 2 touch disjoint files and run in parallel. Phase 3 follows 2 because both edit crates whose macOS reds may share a cause. Phase 4 changes the release gate last, only after the legs it binds are green. Each phase proves itself by a push and a read of the macOS job; a revert of one phase touches only its own files.

## Owner questions

None open.
