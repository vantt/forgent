# Phase 10: Release re-check reaches its owner

Discussion §3 row 16 (a live-proof follow-up loses its due time), D1; task §7.7. Criterion 8.

## Inputs

- `core/instructions/ready-plan-runs-unattended.md` ("Done means others can rely on it", item 1: the lead records a
  live-proof criterion as one named follow-up and asks the secretary to open the row).
- `core/skills/fgos-lead/SKILL.md` (closing report), `core/skills/fgos-secretary/SKILL.md` (opening the row).
- Phase 08's `not-before` due events.

## Files it may write

The phase row's footprint in `plan.md`.

## Steps

1. Instruction text: the follow-up row is opened with `notBefore` set to its due instant (the lead names it in the
   closing report; default: 24 hours after the release that carries the plan is activated) and with its owner in
   `waitingOn` as `owner:<persona>`.
   Assumption to prove at validating: `waitingOn` is the existing row field that can name who the row waits on; if
   validating finds a better existing field, use it, add none.
2. Keeper rule: a `due` event of kind `not-before` whose row names `owner:<persona>` is delivered to that persona's
   mailbox (the head of that persona on this project, else the secretary), once per event.
3. Test in `packages/supervision/rust/tests/keeper.rs`: a follow-up row with `notBefore` and an owner raises one
   event at its instant and one mail to the owner.
4. Regenerate the renders with `npm run build:skills` and the instruction render the repo uses; never hand-edit them.
   Phase 11 owns the generated files, so this phase commits the sources only and phase 11 regenerates.

## Verify

`cargo test -p fgos-supervision` and `fgos coding test run --base <branch point>`; pass when green.

## Rollback

Revert the phase commit.
