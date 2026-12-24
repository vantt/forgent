---
contract: plan-v1
title: "A worktree's installation link is not uncommitted work"
lane: fast
status: draft
blockedBy: []
source:
  - p-nobk65t4lx
footprint:
  - plans/261224-1520-fast-p-nobk65t4lx/**
  - packages/git/rust/src/worktree.rs
  - packages/git/rust/tests/worktree.rs
  - apps/fgos/src/wiring/head_relay.rs
  - apps/fgos/tests/head_relay.rs
  - changelog.d/261224-1425-worktree-remove-installation-link.md
created: 2026-12-24
---

# A worktree's installation link is not uncommitted work

## Outcome

A provisioned worktree links `.fgos/installation` to the main checkout. An ignore rule with a trailing slash does not
match a link, so `fgos worktree remove` and `fgos session finish` read a delivered checkout as dirty. Both now ask one
question of the git component, which leaves out that link and nothing else.

## Acceptance criteria

1. [core] `fgos worktree remove` removes a delivered worktree whose only extra entry is the link to the main
   checkout's installation, keeps the link's target, and still refuses a link that points elsewhere. Proof:
   `cargo test -p fgos-git --test worktree`.
2. [core] `fgos session finish` does not count that link as uncommitted work and still names a real untracked file.
   Proof: `cargo test -p fgos --test all a_finish_is_refused`.

## Non-goals

- Changing any ignore rule, or how the link is made.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-nobk65t4lx | `git` | fast lane: one public dirt question used by removal and finish |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | Leave the link out of the dirt question | - | `packages/git/rust/src/worktree.rs`, `apps/fgos/src/wiring/head_relay.rs` | 1 | done |

## Unattended run

### Host steps
None.

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Single one-phase fast-lane plan.

## Owner questions

None.

## Risks and rollback

- Removal deletes the link just before Git removes the checkout; if Git then refuses, the next head start remakes it.
- Rollback: revert the single land commit.
