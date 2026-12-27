---
contract: plan-v1
title: "The disk floors are judged on every filesystem that holds a build directory, and the build directories are declared once in Convention"
status: draft
blockedBy: []
footprint:
  - packages/convention/contracts/convention.rules.v1.json
  - packages/convention/rust/src/lib.rs
  - packages/convention/rust/src/rules.rs
  - packages/convention/rust/tests/golden.rs
  - packages/process/rust/src/facts.rs
  - packages/git/rust/src/land.rs
  - packages/git/rust/src/lib.rs
  - packages/run-supervisor/rust/Cargo.toml
  - packages/run-supervisor/rust/src/controller/launch.rs
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/src/head_request_names.rs
  - packages/run-supervisor/rust/src/head_request_unsupported.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/run-supervisor/rust/tests/head_ticket_verb.rs
  - packages/execution/checkout/Cargo.toml
  - packages/execution/checkout/src/provision.rs
  - packages/execution/checkout/tests/checkout.rs
  - packages/execution/engine/src/confinement/policy/mod.rs
  - packages/execution/engine/src/confinement/policy/resolver.rs
  - packages/distribution/rust/Cargo.toml
  - packages/distribution/rust/src/targets.rs
  - packages/distribution/rust/tests/targets.rs
  - apps/fgos/src/wiring/worktree.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/head_session/stop.rs
  - Cargo.lock
  - scripts/lib/git-addon-stage.mjs
  - scripts/run-rust-dev-host.mjs
  - scripts/run-tests.mjs
  - test/distribution/git-addon-if-stale.test.mjs
  - packages/run-supervisor/rust/tests/controller_launch.rs
  - .fgos/config.yaml
  - core/config-standard/cleanup.yaml
  - core/config-standard/supervisor.yaml
  - core/config-schema/cleanup.schema.yaml
  - core/config-schema/supervisor.schema.yaml
  - docs/platform/component-boundary.md
  - docs/platform/convention/spec.md
  - docs/platform/packaging-distribution/spec.md
  - docs/platform/supervision/spec.md
  - changelog.d/261227-1520-disk-floor-per-filesystem.md
  - plans/261227-1520-disk-floor-per-filesystem/**
source:
  - p-4rx4bdlmka
created: 2026-12-27
---

# The disk floors are judged on every filesystem that holds a build directory

## Outcome

The trim floor, the trim and the start floor ask the operating system for free space of the filesystem holding each
directory fgOS protects, and a filesystem under its floor loses build outputs from the directories on it. The build
directories fgOS creates are declared once, in a `buildDirectories` section of Convention; the code that creates them
and the cleanup ask it.

## Acceptance criteria

1. [core] With the main checkout and the worktrees on two filesystems and only the second under the floor, the trim
   floor is crossed. Command: `cargo test -p fgos disk_floor`.
2. [core] The trim cuts only directories on the filesystem under its floor, the longest unbuilt idle ones first, keeps
   one a process uses, and stops once the floor is covered. Command: `cargo test -p fgos-distribution --test all`.
3. [core] Convention declares the build directories as strings, refuses an absolute or `..` path, and branches on no
   property. Command: `cargo test -p fgos-convention`.
4. [core] No Rust or script creator of a declared directory names its path itself. Command:
   `rg -n "runtime/(land|release|seat)/cargo-target|runtime/(git-addon|dev-host)'" apps packages/*/rust/src scripts`
   answers only comments and readers that create nothing.
5. [core] The pre-land verify of the branch is passed. Command: `fgos coding verify --base main`.

## Non-goals

- Directories an agent invents (`.cargo-*` beside the worktrees).
- The other Convention faults (row `p-aq3eeqr7wp`).
- The developer cache named by `CARGO_TARGET_DIR` (draft plan `261226-1743-developer-build-cache-budget`). It edits the
  same functions (`targets.rs`, `trim_land_target`); whichever lands second rebases, and that cache should join
  `trim_by_filesystem`.
- A size or free-space figure in Convention.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Declaration of the build directories fgOS creates | convention | at: packages/convention/rust/src/rules.rs; a section beside `identifiers`, not a rule shape |
| The filesystem holding a path, as one fact | process | at: packages/process/rust/src/facts.rs; extends `disk_space` |
| The directory a root name stands for | git | at: packages/git/rust/src/land.rs; survivor: `root_dir`; retired: the worktrees-directory copies in `worktree.rs` and `head_request.rs` |
| Trim judged per filesystem | packaging-distribution | at: packages/distribution/rust/src/targets.rs; reuses `trim_shared_to_budget_and_floor` |
| The directories a disk floor protects | run-supervisor | at: packages/run-supervisor/rust/src/controller/launch.rs; the start floor judges what a start writes, the trim floor adds every linked worktree |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Declare, measure and trim per filesystem](phase-01-declare-measure-and-trim.md) | - | packages/, apps/, scripts/, core/, docs/, test/, changelog.d/261227-1520-disk-floor-per-filesystem.md, Cargo.lock | 1 | draft |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify of the plan's own change | fgos coding verify --base main --worktree <plan-branch worktree> | lead |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| Under the floor the trim now also cuts build outputs of idle lane and worktree builds, not only the four kept caches | the approval question of this plan |

### Split

One change in one land: the declaration and its readers have to move together, nothing on disk changes its place, so
the way back is a revert.

## Owner questions

None open. The owner approved the scope of the row on 2026-12-27.

## Reality check

Reader: none yet; the plan stays `draft` until one reads it.
Worst case: a filesystem under its floor that fgOS cannot free loses every idle build output on it, which costs rebuilds; no source or data is at risk, since only the four output directories of a marked cargo cache are cut.
Not checked: two real filesystems (the tests read injected disks), Windows, macOS.

None.

## Risks and rollback

- Starts are now held when a filesystem they write to is under `supervisor.diskFreeFloorGb`. A full worktree elsewhere
  holds no start; it does turn the cleanup trim on, which cuts only what sits on it.
- The floor trim walks idle builds to order them; on a full disk this adds file reads to a keeper run.
- Rollback: revert the merge. Deleted build output is rebuilt by cargo.
