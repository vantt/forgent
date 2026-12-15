---
contract: plan-v1
title: "Trunk red: the committed config's doc line for runner.confinement.regenerateChain differs from its render"
lane: fast
status: running
priority: P1
blockedBy: []
base: 8b85bf949577304bc9bb4b92a57be4a5bf3647b7
host: fg-server2-jdp2bv
lead: head:lead-forgent-261215-1738-fast-p-7c2be
source:
  - p-ul4fzg7m7f
footprint:
  - plans/261215-1738-fast-p-ul4fzg7m7f/**
created: 2026-12-15
---

# Trunk red: the committed config's doc line for runner.confinement.regenerateChain differs from its render

## Outcome

test/config/committed-config-render.test.mjs fails on main in CI run 49486654358 (commit d703a99ece, test shard 4/5) and reports one drifted line: runner.confinement.regenerateChain (line 278 of .fgos/config.yaml). It fails the whole ubuntu test job, so every plan measures its closing gate against a red trunk. The key was switched on in .fgos/config.yaml by ff50fcb719 (2026-12-15) and its doc line was not rendered again.

## Acceptance criteria

1. [core] test/config/committed-config-render.test.mjs passes in CI on main, with only @fgos:doc lines of .fgos/config.yaml changed and every value and @fgos:why line kept.
2. [core] the land gate passes with the tests the lead names

## Non-goals

- Any change outside the concrete files widened for `p-ul4fzg7m7f` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-ul4fzg7m7f | `config` | fast lane: modifies existing code in area `config` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-ul4fzg7m7f](phase-01-fast-lane.md) | - | `plans/261215-1738-fast-p-ul4fzg7m7f/**` | 1 | ready |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the phase branch with the named tests | fgos land <branch> --test <path> | lead |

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
