---
contract: plan-v1
title: "When a role ends its build output goes at once and its worktree stays for some days"
status: draft
blockedBy: []
source:
  - p-td4njdavyc
footprint:
  - apps/fgos/src/wiring/head_relay.rs
  - apps/fgos/src/wiring/head_session/**
  - apps/fgos/src/wiring/land.rs
  - apps/fgos/src/wiring/session_write_publish.rs
  - apps/fgos/src/wiring/worktree.rs
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/supervision/cleanup.rs
  - apps/fgos/tests/**
  - packages/distribution/rust/**
  - packages/execution/engine/src/confinement/**
  - packages/git/rust/src/worktree.rs
  - packages/land/rust/**
  - packages/run-supervisor/**
  - packages/config/contracts/**
  - packages/host-runtime/contracts/command-manifest.json
  - core/config-standard/cleanup.yaml
  - core/config-schema/cleanup.schema.yaml
  - core/instructions/ready-plan-runs-unattended.md
  - core/skills/**
  - domains/coding/skills/fgos-coding-delivering/**
  - .agents/**
  - plugins/**
  - .claude/**
  - AGENTS.md
  - .fgos/instructions/**
  - docs/platform/**
  - test/**
  - changelog.d/**
  - plans/261224-2109-session-end-cleanup/**
created: 2026-12-24
---

# When a role ends its build output goes at once and its worktree stays for some days

## Outcome

A head whose role is over frees its build directory and the build output of its worktrees at once. The worktree and
branch stay `cleanup.ttlDays` days after their last activity; then the keeper removes a delivered one. An
undelivered or dirty one is never removed automatically. A rotation or sleep keeps the build.

## Acceptance criteria

1. [core] A stop that ends a role for good (`session finish`; a lead or planner whose plan is done or withdrawn)
   frees the head build directory and worktree build output through `cargo clean --target-dir`; a sleep, a rotation
   and a stop of an unfinished role keep it (`cargo test -p fgos --bin fgos head_session`).
2. [core] `session finish` and `land` remove no worktree (`cargo test -p fgos-land`, `cargo test -p fgos`).
3. [core] The keeper offers a delivered worktree only after `cleanup.ttlDays` days idle; 0 offers none; a
   content-delivered (squash) tip counts as delivered; undelivered and dirty ones stay
   (`cargo test -p fgos --test supervision_verbs`).
4. [core] `fgos worktree targets --reap` frees build output of linked worktrees only when idle `cleanup.ttlDays` and
   unused (`cargo test -p fgos-distribution`).

## Non-goals

- A new config key; `cleanup.ttlDays` carries the number of days (`cleanup.leafTtlDays` loses its only reader and
  is retired).
- Build output other than cargo targets and fgOS's own `.fgos/runtime/git-addon` and `dev-host` stages.
- Changing the explicit `fgos worktree remove` verb.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| list and free worktree build output, free one head directory | `packaging-distribution` | extends `targets.rs`, the existing door |
| role-is-over rule in `session stop` | `session-host` | host side in `head_session/stop.rs` |
| head build directory name, shared | `agent-confinement` | beside the resolver that creates it |
| delivered-after-days rule | `supervision` | host side `supervision/cleanup.rs` |
| content-delivery proof exposed read-only | `git` | the removal door's own proof made callable |
| land no longer removes a worktree | `land` | survivor: keeper cleanup; retired: the land worktree-removal port |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Deliver the end-of-role cleanup](phase-01-session-end-cleanup.md) | - | `plans/261224-2109-session-end-cleanup/**` | 1 | draft |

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
One phase: the four removal doors must change together or one of them keeps removing early.

## Owner questions

None.

## Reality check

Reader: none yet; written by the implementer. A reader who did not write it is still needed before `ready`.
Worst case: a role judged over too early costs one rebuild; a worktree judged delivered wrongly is still refused by
the removal door's own proof.
Not checked: an activated release.

## Risks and rollback

- Disk: worktrees live days longer; their build output is freed to pay for it.
- Rollback: revert the land commits.
