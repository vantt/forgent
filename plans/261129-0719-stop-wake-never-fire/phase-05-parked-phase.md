# Phase 5: A parked phase status, and no restart for an all-parked plan

Decision: D5 of `plans/discussions/ds-aozqmqwk5h-stop-wake-never-fire/DISCUSSION.md` (row p-6csvjy3oqv).
Acceptance criterion 6.

## Inputs

- `packages/supervision/contracts/plan-vocabulary.v1.json` (one `statuses` list for plans and phases today).
- `packages/supervision/rust/src/portfolio.rs` (`vocabulary`, the phase table reader, `Phase`).
- `packages/supervision/rust/src/supervisor.rs` (`supervisor plans` rows, `lead_live`, the restart rule).
- `packages/supervision/rust/src/sources.rs` (`Plans`: every running plan with a named lead gets a `needs` record, so the
  keeper starts its lead when not live).
- `scripts/plan-contract-check.mjs` (`STATUSES`, the phase status check) and its test.
- `core/skills/_shared/plan-contract.md` §2 and §4 (status vocabulary), `core/skills/fgos-lead/SKILL.md` and
  `core/skills/fgos-supervisor/SKILL.md` (a park exists only as an event and prose today).

## Footprint

`packages/supervision/contracts/plan-vocabulary.v1.json`, `packages/supervision/rust/src/portfolio.rs`,
`packages/supervision/rust/tests/portfolio.rs`, `packages/supervision/rust/src/supervisor.rs`,
`packages/supervision/rust/src/sources.rs`, `packages/supervision/rust/tests/sources.rs`,
`scripts/plan-contract-check.mjs`, `test/scripts/plan-contract-check.test.mjs`, `core/skills/_shared/plan-contract.md`,
`core/skills/fgos-lead/SKILL.md`, `core/skills/fgos-supervisor/SKILL.md`.

## Steps

1. Vocabulary: add `phaseStatuses`, the plan statuses plus `parked`. Plan `status` keeps the five values; only a phase
   row may be `parked`. Both readers (`portfolio.rs` `vocabulary`, `plan-contract-check.mjs`) read the new list for
   phase rows; no second copy of the list anywhere.
2. Reason and who lifts it: a `parked` phase's file carries one line `Parked: <reason>; lifts: <q-id | plan dir |
   persona>` directly under its H1. The contract check fails a `parked` row whose phase file lacks that line, and
   `portfolio.rs` reads it into the `Phase` it returns. No new store: the plan files are the record.
3. `supervisor plans`: a running plan whose phases not `done`/`withdrawn` are all `parked` reports `parked` with each
   phase's reason and lifter, and is not offered for restart. The `Plans` source in `sources.rs` yields no `needs`
   record for such a plan, so the keeper does not start its lead either. Lifting is a land that sets the phase back
   to `ready`; the next tick then sees the plan as before.
4. Skills: the lead marks a phase `parked` (with the line) where it parks today; the supervisor reads `parked` from
   `supervisor plans` instead of treating the plan as a gone lead. `plan-contract.md` lists `parked` as a phase-only
   status. Generated skill surfaces are regenerated in phase 8, not here.

## Verify

`cargo test -p fgos-supervision --test portfolio --test sources` (plus the `supervisor plans` unit tests in
`supervisor.rs`), and `node --test test/scripts/plan-contract-check.test.mjs`. Pass: a running plan whose remaining
phases are all parked, with no live lead, is reported parked with reason and lifter and gets no restart and no keeper
record; one parked phase beside a `ready` one changes nothing; `parked` as a plan status and a parked row without its
line are refused by the check.

## Rollback

Revert the phase commit; `parked` rows then fail the check again, so revert any plan that used it first.
