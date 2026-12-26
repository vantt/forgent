---
contract: plan-v1
title: "A paths land lists every ignored file of the main checkout in its commit step, so it times out under load"
lane: fast
status: running
blockedBy: []
base: 01fcf1fb317ca19f4d279ddba0c25f2d26f8d574
lead: head:lead-forgent-261226-0903-fast-p-fa446
host: fg-server2-jdp2bv
source:
  - p-7d3bxwnsxr
footprint:
  - plans/261226-0903-fast-p-7d3bxwnsxr/**
  - packages/git/rust/src/scoped_commit.rs
  - packages/git/rust/tests/scoped_commit_sync.rs
  - docs/platform/git/spec.md
  - changelog.d/261226-0910-paths-land-skips-ignored-store-walk.md
created: 2026-12-26
---

# A paths land lists every ignored file of the main checkout in its commit step, so it times out under load

## Outcome

On 2026-12-22 on fg-server two `fgos land --paths` runs ended git-timeout at step commit after 472 s and 519 s: `git ls-files --others --ignored --exclude-standard -z` ran 120 s and was stopped (friction rnd:9078a14f5b7e2a0cabc25cf126dd5952 and rnd:257a7974923e35385996bd6e01a44a0f; load average about 104). At load 6 the same command took 18.1 s and listed 300,386 files. These are the first land timeouts after 8cbcd567ea, and they name the cause row p-szbeke5db4 was looking for. It is the same kind of walk that 8483a13386 removed from worktree create.

## Acceptance criteria

1. [core] A paths land no longer lists the whole ignored tree of the main checkout: the check it serves asks only about the paths it needs, with the same refusals as before proven by the existing scoped-commit tests. A paths land of two files is timed on fg-server before and after with the load noted, and its commit step stays well inside its timeout. Owner: supervisor.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-7d3bxwnsxr` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-7d3bxwnsxr | `git` | fast lane: modifies existing code in area `git` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-7d3bxwnsxr](phase-01-fast-lane.md) | - | `plans/261226-0903-fast-p-7d3bxwnsxr/**`, `packages/git/rust/src/scoped_commit.rs`, `packages/git/rust/tests/scoped_commit_sync.rs`, `docs/platform/git/spec.md`, `changelog.d/261226-0910-paths-land-skips-ignored-store-walk.md` | 1 | running |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the phase branch after the pre-land verification | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
Single one-phase fast-lane plan; the lead widens the footprint to the small file set it needs and closes at branch land.

## Owner questions

None.

## Risks and rollback

- If the fix exceeds 6 code files, touches a guarded path, or needs an owner decision, withdraw the plan, keep the worktree, and raise `fast-lane-escalated` for the full path.
- Rollback: revert the single land commit.
