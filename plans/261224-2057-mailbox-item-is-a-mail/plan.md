---
contract: plan-v1
title: "The agent mailbox calls its item a mail, not a message"
status: draft
blockedBy: []
source:
  - p-hgjdvjh2ug
footprint:
  - plans/261224-2057-mailbox-item-is-a-mail/**
  - packages/mailbox/**
  - apps/fgos/src/wiring/mailbox_*.rs
  - apps/fgos/src/wiring/mailbox_verbs/**
  - apps/fgos/src/wiring/supervision.rs
  - apps/fgos/tests/mailbox_routes.rs
  - apps/fgos/tests/mailbox_sync_child.rs
  - packages/session-host/rust/tests/typed_wake.rs
  - test/live/mailbox-heads.live.mjs
  - core/config-schema/mailbox.schema.yaml
  - core/config-standard/mailbox.yaml
  - core/config-schema/**
  - packages/host-runtime/contracts/command-manifest.json
  - docs/platform/agent-mailbox/spec.md
  - docs/platform/system-overview/spec.md
  - docs/platform/supervision/spec.md
  - docs/platform/session-host/spec.md
  - packages/supervision/rust/src/keep.rs
  - docs/platform/documentation/subcomponents/document-identity/spec.md
  - docs/platform/README.md
  - docs/platform/architecture-map.md
  - packages/component-authority/model/components.yaml
  - changelog.d/**
created: 2026-12-24
---

# The agent mailbox calls its item a mail, not a message

## Outcome

Code names, help text, printed output, specs and skills of the agent mailbox say mail for the item one agent sends another, so the word message stays free for the bus between machines.

## Acceptance criteria

1. [core] A search for message in `packages/mailbox` and the mailbox wiring returns only stored or signed names, names fixed by a CLI or provider, and uses that are not the item.
2. [core] Records and events written before the change are still read, verified and settled, and two releases still exchange mail: stored and signed spellings are unchanged and the mailbox tests that read them pass.

## Non-goals

- Renaming any stored or signed name (listed in `docs/platform/agent-mailbox/spec.md` section 5.6).
- Any behaviour change, new component, config key or verb.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| none (rename inside existing code) | `agent-mailbox` | no new component, door or contract |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Rename the item to mail](phase-01-rename.md) | - | the plan footprint | 1 | draft |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate | fgos release check --worktree <path> | lead |
| land | fgos land deliver-mail-rename | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase: a mechanical rename is only consistent when applied as a whole.

## Owner questions

None.

## Risks and rollback

- A stored spelling renamed by accident breaks old records: the serde renames and the route tests guard it.
- The frame tag an agent reads becomes `<mailbox-mail>`; no program outside the mailbox reads it.
- Rollback: revert the single land commit. No stored data changes shape.
