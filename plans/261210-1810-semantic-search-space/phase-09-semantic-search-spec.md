# Phase 9: semantic-search spec

Decisions honored: SS-D1 to SS-D9. Runs in wave 1 beside phases 1, 2 and 8. Split out of phase 2 on 2026-12-15.

## Inputs

- Discussion §4, §6 and the decision table SS-D1 to SS-D9; plan.md Outcome, Non-goals and the 2026-12-15 note under
  Owner questions (the pin).
- Phase 2's sections "What the crate must carry" and steps 4-5 (the space fields, the two corpus kinds, what each
  lifecycle verb reads, writes and deletes).
- The documentation write door (`core/skills/_shared/write-door.md`): run `fgos doc locate` first and request
  admission for the new unit.

## Footprint

`docs/platform/semantic-search/**`.

## Steps

1. Write `docs/platform/semantic-search/spec.md`, BA-grade and free of Rust names: purpose; what a space is and its
   fields; the two corpus kinds and who may delete where; the two worker kinds and when each fits (a short-lived
   call cannot finish a first index on a thread worker unless it waits); freshness (checked only when someone asks,
   SS-D8); one query names one space (SS-D4); the lifecycle verbs and, per verb, what is read, written and deleted;
   the pin rule (one tag, one crate, the commit recorded) and the licence copies; the model source key.
2. Add "Lịch sử quyết định" with SS-D1 to SS-D9 citing the discussion, and the 2026-12-15 owner direction that moved
   the pin to `v0.9.0` for every crate at once.
3. Leave a "Measured" section with named empty slots for first-query time, index size and per-worktree index; phase 6
   fills them.

## Verify

`fgos convention check` on the new file and the doc gate the write door names. Pass: the spec carries SS-D1 to SS-D9
and every space field of `spaces.v1.json`.

## Rollback

Drop this branch from the integration branch.
