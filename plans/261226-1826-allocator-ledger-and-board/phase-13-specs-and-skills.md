# Phase 13: Specs, skills and changelog

Capability: `docs:write`. Decisions: D14, D16 to D23. Criteria 7, 31.

## Inputs
- `docs/platform/supervision/spec.md` (1.2, 1.3, 4), `docs/platform/{work-state,identity,workflow,session-host,event-store}/spec.md`;
  `fgos doc locate` for each claim; the skills named below.

## Files
`docs/platform/**`, `core/skills/**`, `domains/coding/skills/**`, their generated copies (`npm run build:skills`),
`changelog.d/261226-1826-allocator-ledger-and-board.md`.

## Steps
1. Rewrite Placement as the one rule for all phases; remove what it replaces (the admission host filter, the hint readers, the
   planner cap, the published lead number as the only number). Add the ledger, the seat, the limits and the holds.
2. Record the decisions in the area's decision history, naming what they replace: `ds-wp7ibx6xtx` D5 and the "no online
   coordinator" line of `docs/platform/event-store/spec.md` section 12 (still true of the store; the seat is supervision's).
3. `fgos-secretary`: turn the owner's sentence into a hold, a release, a pin or a board question; say back in one line what
   is held and until when; ask only when the scope is unclear.
4. `fgos-supervisor`: read the board; stop choosing machine or order.
5. `fgos-shaping`, `fgos-coding-planning`, `fgos-coding-delivering`, `fgos-leading`: told to pause, reach a safe point, save, stop; when and how to
   write a wait. `fgos-workflow`: how a domain declares its phases and `person`.
6. Read `docs/knowledge/vi-t-verify-cho-m-t-item-thay-i-skill-prose/write-verify-for-a-skill-prose-change.md` before the skill edits.
7. Write the changelog fragment in the words of a user of fgOS.

## Verify
`npm run build:skills`, `fgos coding authority render --check`, then `fgos coding test run --base allocator-ledger-and-board/plan`. Pass: a
reviewer who did not write it finds each criterion's rule in one place, and no new skill directory exists.

## Rollback
Revert.
