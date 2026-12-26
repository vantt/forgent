---
contract: plan-v1
title: "A rotation keeps the discussion"
status: draft
blockedBy: []
source:
  - p-jdgpyuidop
footprint:
  - apps/fgos/src/wiring/**
  - packages/session-host/rust/src/rotation/**
  - packages/supervision/rust/**
  - core/config-standard/watcher.yaml
  - core/config-schema/watcher.schema.yaml
  - core/skills/**
  - domains/coding/skills/fgos-coding-planning/SKILL.md
  - docs/platform/session-host/spec.md
  - docs/platform/supervision/spec.md
  - changelog.d/261226-1514-rotation-keeps-discussion.md
  - plans/261226-1514-rotation-keeps-discussion/**
created: 2026-12-26
---

# A rotation keeps the discussion

## Outcome

A conversation head is not replaced in the middle of a talk, and its successor knows where the talk stood.
Rules: `docs/platform/session-host/spec.md` section 8.11.

## Acceptance criteria

1. [core] An open or unrecorded talk holds soft, release and sleep for a bounded time; hard and quota ask to record first.
2. [core] Every handoff of a conversation persona carries the last message and reply, redacted.
3. [debt-ok] The successor's first reply is seen on a live head after release. Owner: supervisor.

## Non-goals

A second rotation path. Reading Codex transcripts.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| `rotation/conversation.rs`, `wiring/conversation.rs` | `session-host` | rules and facts of a talking head, behind the existing rotate, sleep, stop and start doors |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Hold and carry the talk](phase-01-keep-the-talk.md) | - | as the plan footprint | 1 | done |

## Risks and rollback

- Text another agent types into a pane counts as the owner's: it can only delay a rotation, never past the bound.
- Rollback: revert the single commit; `talk.json` and `conversation-holds.json` are then unread.

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| land the branch after the pre-land verification | fgos land project/rotation-keeps-discussion | lead |

### Cleanup
Standing rule.

### Beyond the rule
None.

### Split
One phase.

## Owner questions

None.
