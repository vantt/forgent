---
contract: plan-v1
title: "Presence is published once per pulse by the presence job, and mailbox sync no longer publishes it"
status: done
blockedBy: []
source:
  - p-yp2g5xvejt
footprint:
  - plans/261221-2051-presence-heartbeat-verb/**
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/src/wiring/mailbox_sync.rs
  - apps/fgos/src/routing.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/host-runtime/contracts/command-manifest.json
  - packages/host-runtime/contracts/command-routes.json
  - test/rust-host/vectors/envelope/version.json
  - docs/platform/scheduler/spec.md
  - docs/platform/supervision/spec.md
  - changelog.d/261221-2100-presence-heartbeat-verb.md
created: 2026-12-21
---

# Presence is published once per pulse by the presence job, and mailbox sync no longer publishes it

## Outcome

The scheduler's `presence` job runs a verb that exists, `fgos presence heartbeat`, which calls `heartbeat_if_due` once; mailbox sync no longer publishes presence, so a machine with no cross-machine mailbox still shows alive.

## Acceptance criteria

1. [core] `fgos presence heartbeat` is served by the host, is in the command manifest and routes, and refuses an unknown sub-command; the owning proof is `the_presence_heartbeat_verb_is_served_and_a_machine_that_cannot_publish_is_refused_by_name` in `apps/fgos/tests/supervision_verbs.rs`.
2. [core] The `heartbeat_if_due` call in `apps/fgos/src/wiring/mailbox_sync.rs` is deleted in the same change as the verb; the one publisher of presence is the verb.
3. [debt-ok] The supervision and scheduler specs no longer say presence rides mailbox sync.

## Non-goals

- Changing `heartbeat_if_due`, the T/6 floor or the presence record.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Presence published once per pulse | identity | survivor: `apps/fgos/src/wiring/presence.rs` `heartbeat_if_due` called by `fgos presence heartbeat` (the presence job); retired: the call in `mailbox_sync.rs` |
| `fgos presence heartbeat` verb | host-surface | at: apps/fgos/src/wiring/supervision.rs; uses: apps/fgos/src/wiring/presence.rs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Add the presence heartbeat verb and stop mailbox sync publishing](phase-01-presence-heartbeat-verb.md) | - | supervision wiring, mailbox sync, routes, manifest, vector, two specs | 1 | done |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the branch | fgos land presence | secretary |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase, made by hand while `fgos supervisor fast-lane` was blocked (`main-checkout-dirty-overlap`); the row and this plan close in the same change.

## Owner questions

None.

## Risks and rollback

- The verb and the deletion land together; a machine whose scheduler unit is not on the new release would publish no presence until it is.
- Rollback: revert the land commit.
