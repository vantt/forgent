# Phase 08: Any agent adds a row and records an owner answer

Parked: grant question open; lifts: q-bxmxnspogs

Row: p-4kok5xzswe. Capability: `code:implement`.

## Inputs

- Row p-4kok5xzswe (owner order 2026-12-09: every kind of agent may do what the secretary does).
- `apps/fgos/src/wiring/questions.rs`, `apps/fgos/src/wiring/head_questions.rs` (the guard refusing a caller with an
  agent CLI among its ancestors outside the secretary route), `packages/questions/`.
- `apps/fgos/src/wiring/backlog_door.rs`, `backlog_host.rs` (`backlog add` needs a head Identity).
- `docs/platform/identity/spec.md`, `docs/platform/questions/spec.md`.
- The owner's answer to the traceability question (plan.md, Owner questions).

## Footprint

`packages/questions/**`, `apps/fgos/src/wiring/questions.rs`, `apps/fgos/src/wiring/head_questions.rs`,
`apps/fgos/src/wiring/backlog_door.rs`, `apps/fgos/src/wiring/backlog_host.rs`, `docs/platform/identity/spec.md`,
`docs/platform/questions/spec.md`, `changelog.d/non-head-rows-and-answers.md`.

## Steps

1. `backlog add` from a non-head agent: take the writer from Identity the way the secretary's call does (the agent's
   own session writer), refusing only a caller Identity cannot name.
2. `questions answer` from a non-head agent: apply the answered traceability rule (recommended: the answer event
   records the writer and a required `--on-word-of` naming where the owner said it, a message, a chat or a
   question; a missing one is refused by name). The secretary's own path is the same door, not a second one.
3. Owning tests: a non-head agent adds a row; a non-head agent answers a question and the event carries writer and
   source; a call without the source is refused.
4. Update the two specs.

## Verify

`cargo test -p fgos --test questions_verb` and `--test backlog_add` (new cases) pass;
`fgos coding test run --base c03ada21412b4c271dcdb5d000901dab41946bad` green.

## Rollback

Revert the phase commit.
