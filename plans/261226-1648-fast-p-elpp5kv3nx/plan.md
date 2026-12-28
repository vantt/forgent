---
contract: plan-v1
title: "The keeper cannot start a planner or shaper for a discussion with a long directory name: the shortened head name does not resolve back"
lane: fast
status: ready
blockedBy: []
base: b6869909ac50b0e69c2bf0c4d43cd9f66feabbbb
host: fg-server2-jdp2bv
source:
  - p-elpp5kv3nx
footprint:
  - plans/261226-1648-fast-p-elpp5kv3nx/**
  - apps/fgos/src/wiring/head_relay.rs
  - changelog.d/261228-0737-long-discussion-head-names-resolve.md
created: 2026-12-26
---

# The keeper cannot start a planner or shaper for a discussion with a long directory name: the shortened head name does not resolve back

## Outcome

The keeper names the head with `portfolio::head_name`, which cuts a long discussion directory to 32 characters and adds a hash tag (`forgent-ds-q6kga54hr6-disc-34cd0`). `resolve_discussion` in apps/fgos/src/wiring/head_relay.rs only matches by prefix, so it refuses `discussion-not-found`. `resolve_plan` in the same file already resolves the tagged form for plans. Every discussion written by discovery is named `ds-<id>-discover-p-<id>`, which is always too long, so none of them gets its planner or shaper until a supervisor starts it by hand.

## Acceptance criteria

1. [core] A planner or shaper named by `portfolio::head_name` for a long discussion directory resolves to exactly that discussion, by the same tag rule `resolve_plan` uses (one shared rule, no second copy). A tag that fits no directory still refuses `discussion-not-found`. An owning test uses a `ds-<id>-discover-p-<id>` directory for both personas.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-elpp5kv3nx` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-elpp5kv3nx | `session-host` | fast lane: modifies existing code in area `session-host` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-elpp5kv3nx](phase-01-fast-lane.md) | - | `plans/261226-1648-fast-p-elpp5kv3nx/**`, `apps/fgos/src/wiring/head_relay.rs`, `changelog.d/261228-0737-long-discussion-head-names-resolve.md` | 1 | ready |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the plan branch after the review and the pre-land verification | fgos land <branch> | lead |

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
