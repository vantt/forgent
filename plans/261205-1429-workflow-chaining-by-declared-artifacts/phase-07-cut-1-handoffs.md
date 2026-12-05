# Phase 7: Cut 1, hand-offs through the seam

Parked: runs on phase 6's item records, which wait on set A's read port; lifts: 261125-2137-domain-agnostic-item-component

Honors DB6 cut 1 (the two hand-written hand-offs become route rows and their code is deleted in the same
change), DB3 (the supervisor only triggers runners within caps through `workflow-cases`), criterion 3 carried
`[core]` from `ds-3in4yb5thk`. Admission (footprint, budgets, capacity) stays in `admit_ready` (set C).

## Inputs
- Phase 6 on main: `fgos workflow records --json` emits `needs: {kind: role, ref: planner}` for a settled
  discussion and `{kind: role, ref: lead}` for a ready plan.
- `packages/supervision/rust/src/discussion_source.rs` (533 lines), `sources.rs`, `lib.rs`, `wake.rs`
  `admit_ready` (l.499-610, the `ports.start.start("lead", name)` call).
- Wiring and callers: `apps/fgos/src/wiring/supervision.rs` (`claim_planner`, l.1016+), `migrate.rs`,
  `metrics_sources.rs`, `apps/fgos/src/main.rs`, `apps/fgos/tests/supervision_verbs.rs`,
  `packages/supervision/rust/tests/discussion_source.rs`, `packages/supervision/rust/tests/keeper.rs`,
  `src/session-host/head-start.mjs`, `packages/git/contracts/mutation-census.v1.json`.
- `core/skills/fgos-supervisor/SKILL.md` (settled-discussion planner start), `docs/platform/supervision/spec.md`
  l.89 (read only; phase 10 edits it).

## Footprint
`packages/supervision/**`, `apps/fgos/**`, `src/session-host/head-start.mjs`, `test/session-host/**`,
`packages/git/contracts/mutation-census.v1.json`, `core/skills/fgos-supervisor/**` and its rendered copies,
`changelog.d/261205-handoffs-through-workflow-seam.md`.

## Steps
1. Make the keeper start a head for a `workflow-cases` record whose `needs.kind` is `role` (`planner`, `lead`,
   `shaper`), within the existing caps, through the same start port `admit_ready` uses. Keep the cross-machine
   `claim-planner` claim as the start-time guard for a planner record (it prevents two machines starting one
   planner; it does not decide who comes next).
2. `admit_ready`: keep admission (picking `ready`, footprint, budgets, capacity, writing `running`/`lead`/
   `base`); delete its `start("lead", …)` call. The lead now starts from the item record for plan `ready`
   once admission has written `running`. Check the order: admission first, start second, never a lead for
   an unadmitted plan.
3. Delete `discussion_source.rs`, its registration in `sources.rs`/`lib.rs`/`wake.rs`, and every wiring use
   (`migrate.rs`, `metrics_sources.rs`, `main.rs`, `head-start.mjs`, mutation census entry).
4. Remove the settled-discussion → planner start from `core/skills/fgos-supervisor/SKILL.md`; the
   standing-order step planner (from `plans/standing-orders.md`) is a different flow and stays. `npm run build:skills`.
5. Tests: retire `packages/supervision/rust/tests/discussion_source.rs`; its owning proof moves to one keeper
   test in `tests/keeper.rs`: a settled discussion and a ready plan, fed as item records, each yield exactly
   one start; an unadmitted ready plan yields none. Name that test in the commit.
6. `changelog.d/261205-handoffs-through-workflow-seam.md`.

## Verify
`cargo test -p fgos-supervision` and `cargo test -p fgos` (apps/fgos) green; `rg -n "discussion_source|DiscussionSource" packages apps src` returns nothing;
`rg -n 'start\("lead"' packages/supervision` returns nothing; `npm test` green.

## Rollback
Revert the commit (no state outside the worktree changes; discussions keep their frontmatter).
