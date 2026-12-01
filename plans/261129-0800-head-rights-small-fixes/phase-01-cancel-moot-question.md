# Phase 1: The supervisor and the secretary may cancel a question they did not ask

Decision: HR-D1 of `plans/discussions/ds-5uimz4g5yu-head-rights-small-fixes/DISCUSSION.md`. Acceptance criteria 1 and 2.

## Inputs

- `packages/questions/rust/src/usecase.rs`: `may_close` (shared today by `ask --supersedes`, `ack` and `cancel`),
  `not_asker`, `ack`, `cancel`, and `SECRETARY_ROLE` (the prefix `head:secretary`).
- `packages/questions/rust/src/caller.rs`: `Caller`, `head_roles`, `is_head`.
- `packages/questions/rust/tests/store_usecases.rs`: the owning test
  `the_asker_the_same_head_role_and_for_unroled_or_migrated_questions_any_head_may_ack`, its helpers `closing` and
  `can_ack`, and `ack_needs_an_answer_and_cancel_needs_open_or_answered` (state rules, unchanged).
- `packages/questions/contracts/refusals.v1.json` (`not-asker` row), `packages/run-supervisor/contracts/head-request.v1.json`
  (`questions cancel` entry), `docs/platform/questions/spec.md` §5 table.

## Footprint

`packages/questions/rust/src/usecase.rs`, `packages/questions/rust/tests/store_usecases.rs`,
`packages/questions/contracts/refusals.v1.json`, `packages/run-supervisor/contracts/head-request.v1.json`,
`docs/platform/questions/spec.md`.

## Steps

1. In `usecase.rs`, keep `may_close` as the ack rule (used by `ack` and `ask --supersedes`, unchanged). Add the cancel
   rule beside it: `may_close` or the caller holds a `head:` role starting with `head:supervisor` or `head:secretary`.
   Name the two prefixes as constants next to `SECRETARY_ROLE` (reuse it for the secretary). `cancel` uses the cancel
   rule; nothing else changes in `cancel` (reason still required, state still open or answered, the record still
   `by` = caller handle and `reason`).
2. The `not-asker` refusal message for `cancel` names the wider rule (a supervisor or secretary head may also cancel).
3. Extend the owning test (one test, renamed to name both verbs, e.g. "who may ack and who may cancel"): with an asker
   `head:coder-x` whose session is not the caller (the asker has ended: no session of its role calls), a
   `head:supervisor-forgent` caller and a `head:secretary-miu` caller each cancel an open question and an answered one;
   the last event is `questions.cancelled` with `by` = that caller's handle and the given `reason`; no
   `questions.answered` event follows the cancel; the same callers' `ack` on an answered question is refused
   `not-asker`; a `head:coder-y` caller is still refused `not-asker` on cancel. Do not add a second test file or test.
4. Update the `not-asker` `when` in `refusals.v1.json`, the `questions cancel` `does` line in `head-request.v1.json`
   ("cancels an open or answered question the head may close: its own, its role's, or any as supervisor or secretary"),
   and split the §5 row in `docs/platform/questions/spec.md` into `ack` (today's rule) and `cancel` (today's rule plus a
   `head:supervisor*` or `head:secretary*` caller; the record names the closer; no answer is written).

## Verify

`cargo test -p fgos-questions --test store_usecases`. Pass: the extended owning test passes and every other test in the
file passes unchanged. Then `cargo test -p fgos-questions` and `cargo test -p fgos --lib` (the head-socket route) pass.

## Rollback

Revert the phase commit; cancel returns to the ack rule. Cancel events written meanwhile stay valid.
