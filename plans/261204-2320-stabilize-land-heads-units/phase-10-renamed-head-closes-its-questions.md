# Phase 10: A renamed head can ack and cancel the questions it asked under its old role

Capability: `code:implement`. Row: `p-siwamt2owf`.

## Facts

`may_close` (`packages/questions/rust/src/usecase.rs:163-174`) matches the asker's session id or one of its `head:`
roles; the asker is stored with its roles fixed (`record.rs:59-75`). The question-answered successor takes its name from
the asker role (`successor()`, `packages/supervision/rust/src/supervisor.rs:188-205`, through `StoreAskers`,
`apps/fgos/src/wiring/supervision.rs:1459-1472`). There is no head-rename verb: the rename of 2026-12-04 was done by
hand by the secretary (a new session under the new name), so no store records that the new role continues the old one.

## Steps

1. Find whether any existing store records the continuation (the identity session records, the discussion's `session`
   field, a `session restore role` move). If one does, `may_close` and `StoreAskers` resolve the asker through it, with a
   case in `packages/questions/rust/tests/store_usecases.rs` (`can_ack` :609, `can_cancel` :625): the renamed head acks
   and cancels, and the successor starts under the new name.
2. If none does, carrying a role across a rename needs a new record or verb (a new mechanism, RUL104): stop, write the
   options with their cost in the report, and the lead asks the secretary for the owner question. Nothing is built.

## Verify

Either step 1's test passes with `cargo test -p fgos-questions --test store_usecases`, or the report holds step 2's
options and the row stays open naming them.
