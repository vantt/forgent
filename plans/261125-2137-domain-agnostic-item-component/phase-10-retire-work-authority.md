# Phase 10: Retire Work's item authority and goal verbs

Status: ready. Capability: code:implement. Decisions: D4 (goal tiers retired), D5, D26 (a), D36, criterion 8a, row 51, row 54, L10.

## Inputs
- `src/state/store.mjs` (`goal.focus`, `goalFocusShow`, `EDITABLE_FIELDS` incl. `goalTier`), `src/state/graph-metrics.mjs` goal-scoped wrappers, `src/state/status-fsm.mjs`, `src/cli/command-registry.mjs` (`goal`, `--goal-tier`), `bin/fgos.mjs`.
- `apps/fgos-gateway/src/mcp.rs` bound functions (read only: what must not break).
- `core/skills/_shared/owner-communication.md` (mentions goal tiers).

## Footprint
- `src/state/**`, `src/cli/command-registry.mjs`, `bin/fgos.mjs`
- `test/state/**`, `test/cli/**`, `test/e2e/**`, `test/node-files-baseline.txt`
- `core/skills/_shared/owner-communication.md`, `changelog.d/261205-work-goal-and-item-verbs-retired.md`

## Carried from wave 1 (lead decision, 2026-12-09)
- Phase 1 narrowed only `meaning` and `summary` of the `work-item` row. When this phase removes Work's item authority, also narrow the row's `owns` and `mustNotOwn` lists and drop the aliases `vòng đời công việc` and `Work Lifecycle Engine` in `packages/component-authority/model/components.yaml` (inside the plan footprint), then run `fgos authority render`.

## Steps
1. Inventory every Work verb and its consumers (gateway bindings, skills, scripts, tests) into the phase report; run GitNexus `impact` on `goalFocusShow`, the `goal.focus` writer and the goal-scoped wrappers, with an `rg` cross-check over `bin/fgos.mjs`.
2. Delete `fgos goal set|show`, `goal.focus`, `goalTier` and `--goal-tier` and the goal-scoped wrappers (replaced by `fgos backlog query goal|goals`); the gateway binds none of them.
3. Find every portfolio or head flow that still writes the frozen store and repoint it to the door; list the writers that remain (the gateway's bindings, the runner of set B, the frontier of set C) with their owning set in the report.
4. `status-fsm.mjs` stays only as the frozen store's fold; add a header line naming the record (`packages/work-item/`) as the item authority and the last of sets A, B, C as its deleter.
5. Each retired test names its new owner (a `fgos-work-item` or `backlog_door` test) or the removed behaviour in the commit body.
6. Edit `owner-communication.md` to the goal list (no tiers); do not run `build:skills` here (phase 11 or 16 renders).
7. Write `changelog.d/261205-work-goal-and-item-verbs-retired.md` naming the retired verbs and flags.
8. Raise the gateway rebind (host step): `fgos supervisor raise --kind coordination-help` naming `list_work`, `submit_work`, `get_work`, `move_work` → `fgos backlog`, to ds-64l3h22msc's owner.

## Verify
`npm test` passes; `rg -n "goal set|goalFocusShow|goal-tier|goalTier" src bin` finds nothing; `fgos goal` reports an unknown verb.

## Rollback
`git revert` the phase commit.
