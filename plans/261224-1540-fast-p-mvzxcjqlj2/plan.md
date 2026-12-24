---
contract: plan-v1
title: "The tracked mutation census makes every two Rust branches conflict"
status: draft
blockedBy: []
source:
  - p-mvzxcjqlj2
footprint:
  - plans/261224-1540-fast-p-mvzxcjqlj2/**
  - .agents/skills/fgos-coding-delivering/SKILL.md
  - .fgos/config.yaml
  - .githooks/pre-commit
  - changelog.d/261224-1540-mutation-census-computed-when-checked.md
  - docs/platform/architecture-map.md
  - docs/platform/component-boundary.md
  - docs/platform/git/spec.md
  - docs/platform/packaging-distribution/contracts/setup-doctor-registry.md
  - domains/coding/skills/fgos-coding-delivering/SKILL.md
  - packages/component-authority/model/contracts.yaml
  - packages/component-authority/model/doors/temp-file-name-of-a-node-write-then-rename.yaml
  - packages/git/contracts/mutation-census.v1.json
  - plugins/fgOS/skills/fgos-coding-delivering/SKILL.md
  - scripts/git-one-door-scan.mjs
  - test/git/one-door.test.mjs
  - test/githooks/census-drift.test.mjs
  - test/scripts/git-one-door-declarations.test.mjs
  - test/setup/git-mutation-census.test.mjs
  - test/suite-baseline.json
created: 2026-12-24
---

# The tracked mutation census makes every two Rust branches conflict

## Outcome

The one-door census was a tracked file holding one digest over every scanned file, so any two branches that changed
Rust conflicted on it and repeated the closing gate. It is now computed when checked and stored nowhere. The repository
test scans the checkout it runs in and requires zero undeclared Git spawn sites; the pre-land regenerate chain still
runs the same scan. What only served the tracked copy is gone, which supersedes the 2026-10-24 pre-commit rule (recorded
in the Git spec's decision history). Settled in `plans/discussions/ds-qy32wvpy33-discover-p-mvzxcjqlj2/DISCUSSION.md`.

## Acceptance criteria

1. [core] No census file is tracked, and nothing writes or reads one. Proof: the discovery verify command.
2. [core] A Git spawn outside the driver fails the repository test, which scans the live checkout. Proof:
   `test/setup/git-mutation-census.test.mjs`.
3. [core] The pre-land regenerate chain runs the scan without writing, so a new site still fails before land.
4. [core] A change to Rust, script or skill files selects the repository test in the affected-test run, and the test
   is cheap enough not to be deferred. Proof: its dependency record holds the product directories; the scan measures
   about 5 CPU seconds against the 20 second deferral floor.

## Non-goals

- Any change to what the scan judges or to the owner declarations; its result on the checkout is unchanged.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-mvzxcjqlj2 | `git` | removes the `git/mutation-census.v1` contract |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | Compute the census at check time | - | every path of the frontmatter `footprint` | 1 | done |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree /home/vantt/projects/forgent-worktrees/fast-p-mvzxcjqlj2 | lead |
| after land, from the main checkout: rebuild the test dependency map and check the census test's entry holds the product directories | fgos coding test refresh | lead |

### Cleanup
Standing rule.

### Beyond the rule
None. The `verify.regenerate` edit removes a write step and its generated file; it adds no grant and no
`protectedConfigPaths` key.

### Split
One phase, landed in one step: the tracked file and everything that reads it go together, and a revert restores all of it.

## Owner questions

One approval question about the whole plan.

## Risks and rollback

- A dependency map recorded before this change ties the repository test to Node files only, so until
  `fgos coding test refresh` (or a `--record` run) a Rust-only change does not select it. Until then the only cover is
  the regenerate chain's scan, which depends on the author running that step; no check or gate fails when it is
  skipped. Other machines need the same refresh.
- Another branch that still carries the census file meets a modify/delete conflict once: rebase, keep it deleted, run
  regenerate and verify again. Known on 2026-12-24: `261223-0541-fast-p-gfclyktgb4/plan`,
  `261223-2330-lead-verify-ticket/plan`, `261224-0020-fast-p-fkbm6ao62y/plan`,
  `261224-0717-git-journal-drains-finished-transfers/plan`, `land-refuses-second-plan-branch/plan`.
- `.githooks/pre-commit` keeps one import the removed check used; it has no effect.
- Rollback: revert the single land commit.

## Reality check

Reader: a fresh agent that did not write the plan; it read the plan, discussion, diff, code, config and the dependency map, and ran the one-door scan once on the branch (0 undeclared sites).
Worst case: a new raw Git spawn whose author skips the manual regenerate step reaches main unnoticed on a machine whose dependency map was not refreshed; the first catch is then CI's full run.
Not checked: the dependencies a recorded run writes for the new test; the scan in a confined write seat without a git addon; maps on other machines.

| finding | disposition |
|---|---|
| The stored dependency map ties the census test to old Node files only, so criterion 4 does not hold until a refresh. | accepted: added the refresh host step after land. |
| The regenerate chain's cover is a doctrine step that no gate enforces. | accepted: the risk now says so; adding the scan to `verify.checks` is a new gate and stays outside this plan. |
| Five unmerged plan branches still change the deleted file. | accepted: named in Risks with the fix. |
| The phase row listed 5 paths while the phase changed the whole footprint. | accepted: the row points at the frontmatter footprint. |
| `.githooks/pre-commit` keeps an unused import. | deferred: recorded in Risks; dropping it would repeat the verify and closing gate. |
