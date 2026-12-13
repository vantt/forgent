# Phase 3: Question deadline, boundary and the defaulted record

Waits on owner question 2 (`reports/question-2.json`). Serves acceptance criteria 5, 6 and 7. The watcher step that
calls the new use case is phase 6.

## Inputs

- `plan.md` (Outcome, criteria 5-7); `docs/platform/questions/spec.md` (all: shape, fold, verbs, section 5.1 on adding
  fields and types at `schemaVersion` 1, hook).
- `packages/questions/contracts/` (`questions-input.v1.json`, `question-event-payloads.v1.json`,
  `question-event-streams.v1.json`, `refusals.v1.json`), `packages/questions/rust/src/` (`shape.rs`, `record.rs`,
  `store.rs` fold, `usecase.rs`), `packages/questions/rust/observe-kinds.json`, its tests.
- Every exhaustive match on `fgos_questions::store::State`: `apps/fgos/src/wiring/questions.rs`,
  `apps/fgos/src/wiring/authority.rs` (approvals adapter), and `rg -n "store::State|State::Acked" apps packages`.
- `core/questions/definitions/question-answered.query.json` (the shape to copy).
- `core/skills/_shared/owner-communication.md` (decision question section).

## Files this phase may write

`packages/questions/contracts/**`, `packages/questions/rust/**`,
`core/questions/definitions/question-defaulted.query.json`, `apps/fgos/src/wiring/questions.rs`,
`apps/fgos/src/wiring/questions_hook.rs`, `apps/fgos/src/wiring/head_questions.rs`,
`apps/fgos/src/wiring/authority.rs`, `apps/fgos/tests/questions_verb.rs`, `apps/fgos/tests/questions_hook.rs`,
`apps/fgos/tests/questions_head.rs`, `apps/fgos/tests/authority.rs`, `docs/platform/questions/spec.md`,
`core/skills/_shared/owner-communication.md`.

## Steps

1. Contracts: `questions-input.v1.json` gains optional `deadline` (RFC 3339 UTC string) and `boundary` (enum `grant`,
   `sandbox`, `protected-config`, `locked-law`); both allowed only on a decision question (the `decided` branch);
   `deadline` and `boundary` exclude each other. The `asked` payload carries both when given. The stream contract gains
   type `defaulted` with payload `{id, at, default, deadline}`. `refusals.v1.json` needs no new code
   (`question-unclear` names the field).
2. `shape.rs`: enforce the rules (a past `deadline` is refused `question-unclear` naming `deadline`).
3. Fold (`store.rs`): state `Defaulted`; `defaulted` needs `open` and no answer; `answered` is taken when no earlier
   answer exists and the question is not cancelled (from open, defaulted, or acked after a default); `acked` needs
   `answered` or `defaulted`; `cancelled` needs open, answered or defaulted. A record that does not fit is ignored by
   the fold and refused by the verb, as today.
4. Use case `apply_due_defaults(log, machine, now, default_after_minutes) -> Vec<id>` in `usecase.rs`: one
   `defaulted` per open decision question asked on `machine`, with no `boundary` and a stated default, whose deadline
   (own, else `askedAt + default_after`) is at or before `now`; nothing at all when `default_after` is 0 (the off
   switch, own deadlines included); idempotent. Observe projection kind `fgos.question.defaulted` in `observe-kinds.json`; definition
   `core/questions/definitions/question-defaulted.query.json` (defaulted, not acked, not cancelled, not answered),
   `nextCommand` `fgos questions show <subject.id>`.
5. Wiring: `questions.rs` prints `defaulted` with the default and `answer still accepted` in `list` and `show`;
   `authority.rs` maps `Defaulted` to not answered (`QuestionState::Open`); `questions_hook.rs` gives a defaulted,
   unacked question of the session the same one-line notice and one Stop block as an answered one; `ack` of a
   defaulted question works from the head socket (`head_questions.rs` only if its match needs it).
6. Tests (each title names its behaviour; extend the owning file): `packages/questions/rust/tests/store_usecases.rs`
   and `store_fold_source.rs` (criterion 5), `apps/fgos/tests/authority.rs` (criterion 6: `--approved-by` a defaulted
   id refused `approval-not-answered`), `apps/fgos/tests/questions_verb.rs` and `questions_hook.rs` (criterion 7).
7. Spec: `docs/platform/questions/spec.md` sections 2, 3, 4, 7, 8 and the compatibility note of 5.1 (the new fields
   are skipped by an older release; roll out every machine together). `owner-communication.md`: one paragraph: a
   decision question defaults at its deadline unless it carries `boundary`; mark every question about a grant, the
   sandbox, a protected config key or a locked law `boundary`.
8. Run the land-ready close step of `domains/coding/AGENTS.md`; commit.

## Verify

`cargo test -p fgos-questions`, `cargo test -p fgos --test questions_verb --test questions_hook --test questions_head
--test authority`; all pass. Land with `fgos land <branch>` (crate tests run through the land gates).

## Rollback

Revert the land commit. No `defaulted` record is written before phase 6 runs the use case, so the revert leaves no
record behind.
