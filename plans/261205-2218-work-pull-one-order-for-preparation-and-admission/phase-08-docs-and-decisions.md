# Phase 8: Docs, supervisor skill and decision history

Hold (written as a hold, not a park: a parked phase blocks admission, backlog p-qo6dsjzbfu): do not start until `261205-1429-workflow-chaining-by-declared-artifacts` is `done`. Documents phases 2-7, which wait on sets A and B.

Status: parked. Capability: code:implement. Decisions: all of D14-D21 as built; L5 question 6.

## Inputs
- Phases 2-7 on main. `docs/platform/supervision/spec.md` (Shared Entities "Plan" l.73, flow "Wake to admission" l.131, the "Lịch sử quyết định" section); `docs/platform/resource-referee/spec.md`; `core/skills/fgos-supervisor/SKILL.md`; `docs/platform/governance.md#decision-scope-to-holder-table`.

## Footprint
`docs/platform/supervision/spec.md`, `docs/platform/resource-referee/spec.md`, `docs/decisions/index.md`, `core/skills/fgos-supervisor/**`, and its rendered copies `.agents/skills/fgos-supervisor/**`, `plugins/fgOS/skills/fgos-supervisor/**`, `.claude/skills/fgos-supervisor/**`.

## Steps
1. Find each unit that already carries the claim with `fgos doc locate` (documentation write door) and grow it there.
2. Supervision spec:
   - "Wake to admission" becomes admission, then the preparation pull: ceiling, portfolio verdict, pull order, capacity room, next freed slot, no pre-emption;
   - the "Plan" row says that admission reads the item through `source`;
   - add a "Pull order" business rule with the five keys and the goal-less slot;
   - add a decision-history entry for ds-ipvis4jkpc D14-D21, with its id from `fgos identity mint d-adr`.
3. Referee spec: list `portfolio_verdict` as a caller and give the portfolio ruleset (collision advisory).
4. Supervisor skill: the wake now prepares committed items in pull order, jumps are reported rather than asked, and the reminders are owner questions. Then run `npm run build:skills`.
5. Regenerate `docs/decisions/index.md` with `fgos decision-index`. Never edit it by hand.

## Verify
`npm test` (docs and skill render checks) passes, `npm run build:skills` leaves no diff on a rerun, and `fgos decision-index --check` (or its equivalent) is clean.

## Rollback
`git revert` the phase commit.
