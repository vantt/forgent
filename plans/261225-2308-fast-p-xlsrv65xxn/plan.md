---
contract: plan-v1
title: "A shaper cannot record the owner's chat answer when its question's ref uses the discussion directory name"
lane: fast
status: running
blockedBy: []
base: 198b88bfb4e42583abe9632a25c7fc70c57941ba
lead: head:lead-forgent-261225-2308-fast-p-597c4
host: fg-server-sqs7es
source:
  - p-xlsrv65xxn
footprint:
  - plans/261225-2308-fast-p-xlsrv65xxn/**
  - packages/questions/rust/src/refcheck.rs
  - packages/questions/rust/tests/store_usecases.rs
  - changelog.d/261226-0039-shaper-answers-by-directory-ref.md
created: 2026-12-25
---

# A shaper cannot record the owner's chat answer when its question's ref uses the discussion directory name

## Outcome

On 2026-12-24 the owner answered A in a shaper's chat. `fgos questions answer q-2ima5h7cf2 --option A` was refused answer-not-owner. The ref was discussion:ds-2wtoh47ykq-discover-p-efs4d6tw4k#Q1, the directory-name form that the ask door accepts and fgos-shaping's exits.md allows. is_own_discussion (packages/questions/rust/src/refcheck.rs:130) compares the ref's name with topic_of_dir(<branch dir>), which strips the ds- id, so the full name never matches. Asking again as discussion:discover-p-efs4d6tw4k#Q1 and answering worked at once. Several open shaper questions on that day use the full form.

## Acceptance criteria

1. [core] A shaper records the owner's answer to a question of its own discussion whether the ref names the topic or the directory; another discussion's question is still refused answer-not-owner; a test owns both forms.
2. [core] the pre-land verification of the domain doctrine passes on the branch before its land

## Non-goals

- Any change outside the concrete files widened for `p-xlsrv65xxn` (at most 6 files, none on a guarded path).
- Any new component, door, contract, config key, or owner decision.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| fix for p-xlsrv65xxn | `questions` | fast lane: modifies existing code in area `questions` |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Execute fast-lane row p-xlsrv65xxn](phase-01-fast-lane.md) | - | `plans/261225-2308-fast-p-xlsrv65xxn/**`, `packages/questions/rust/src/refcheck.rs`, `packages/questions/rust/tests/store_usecases.rs`, `changelog.d/261226-0039-shaper-answers-by-directory-ref.md` | 1 | running |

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
