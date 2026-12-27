---
contract: plan-v1
title: "A confined head records the owner's click through its request socket"
status: draft
blockedBy: []
source:
  - p-woywttax5c
footprint:
  - plans/261226-2245-click-in-asking-session/**
  - apps/fgos/src/routing.rs
  - apps/fgos/src/wiring/head_questions.rs
  - apps/fgos/src/wiring/human_gate.rs
  - apps/fgos/src/wiring/questions_hook.rs
  - apps/fgos/tests/questions_hook.rs
  - changelog.d/261226-2245-click-in-asking-session.md
  - core/skills/fgos-routing/SKILL.md
  - core/skills/fgos-secretary/references/owner-questions.md
  - core/skills/fgos-shaping/SKILL.md
  - docs/platform/human-gate/spec.md
  - docs/platform/questions/spec.md
  - docs/platform/session-host/spec.md
  - packages/host-runtime/contracts/command-manifest.json
  - packages/human-gate/rust/src/channel.rs
  - packages/human-gate/rust/src/ops.rs
  - packages/questions/rust/src/usecase.rs
  - packages/questions/rust/tests/store_usecases.rs
  - packages/run-supervisor/contracts/head-request.v1.json
  - packages/run-supervisor/rust/src/head_request.rs
  - packages/run-supervisor/rust/tests/head_request.rs
  - packages/run-supervisor/rust/src/head_request_names.rs
  - packages/session-host/contracts/head-permissions.v1.json
  - packages/session-host/rust/src/rotation/last_message.rs
  - packages/session-host/rust/tests/permissions.rs
  - .agents/skills/fgos-routing/SKILL.md
  - .agents/skills/fgos-secretary/references/owner-questions.md
  - .agents/skills/fgos-shaping/SKILL.md
  - plugins/fgOS/skills/fgos-routing/SKILL.md
  - plugins/fgOS/skills/fgos-secretary/references/owner-questions.md
  - plugins/fgOS/skills/fgos-shaping/SKILL.md
created: 2026-12-26
---

# A click in the asking session

## Outcome

The owner clicks an option in a confined head's own `AskUserQuestion` prompt and the question is answered. Nobody types
a terminal command. The terminal and the dashboard stay as fallbacks.

Origin: row `p-woywttax5c`; owner decision 2026-12-26 (the confined session asks the host itself, and a confined agent
forging a click on its own question is accepted).

## Acceptance criteria

1. [core] A confined head's hook records the click through its request socket, `via` `hook:claude-forwarded`, and is
   refused `click-not-in-transcript` when the transcript shows no such prompt. (`cargo test -p fgos --test
   questions_hook`)
2. [core] Only an open question asked by that session or its head role takes it, and only with one of its options.
   (`cargo test -p fgos-questions --test store_usecases`)
3. [core] Every persona may forward its click and none gains `questions answer`. (`cargo test -p fgos-session-host
   --test permissions`)
4. [core][live-proof: supervisor] After activation and a head restart, one owner click in a confined head shows `via`
   `hook:claude-forwarded` in `fgos questions show <id>`.

## Non-goals

- Proving the click is real: the CLI writes the prompt's result only after the hook ends.
- Codex and agy, which have no such hook. Settling whether a shaper's record counts (row `p-j4flc6ls6b`).

## Authority map

| New thing | Model row | Note |
|---|---|---|
| The forwarded click route on the questions door | `questions` | extends `answer_from_tool_result`; at: packages/questions/rust/src/usecase.rs |
| The `questions click` head verb | `run-supervisor` | one row of the existing request route; at: packages/run-supervisor/rust/src/head_request.rs |
| The transcript check | `session-host` | extends the transcript reader; at: packages/session-host/rust/src/rotation/last_message.rs |

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Forward, check, record](phase-01-forward-check-record.md) | - | the plan footprint | 1 | draft |

## Unattended run

### Host steps

| step | argv | executor |
|---|---|---|
| pre-land verify | fgos coding verify --base main --worktree <path> | lead |
| land | fgos land project/click-in-asking-session | lead |

### Cleanup

Standing rule.

### Beyond the rule

| item | question |
|---|---|
| A new grant: every head persona may send `questions click`, and a confined agent can forge a click on its own question, gates and merge consent included | decided by the owner in chat on 2026-12-26; no q- id exists |

### Split

One phase: the hook, the route and the record only work together.

## Owner questions

None.

## Reality check

Reader: none yet; the plan was written by its implementer.

## Risks and rollback

A head started on an older release is refused `verb-not-granted` until restarted. Revert the land commit; recorded
answers keep their `via`, which an older release does not count as a gate grant.
