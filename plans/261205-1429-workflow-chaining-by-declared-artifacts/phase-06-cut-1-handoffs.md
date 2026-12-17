# Phase 6: Cut 1, hand-offs through the seam

Honors DB6 cut 1 (the two hand-written hand-offs become route rows and their code is deleted in the same change),
DB3 (the supervisor only triggers runners within caps through `workflow-cases`), criterion 3 carried `[core]` from
`ds-3in4yb5thk`. Admission (footprint, budgets, capacity) stays in `admit_ready` (set C).

Re-planned 2026-12-16 against the code as it is now:
- The keeper's `discussions` source is `sources::Discussions` in `packages/supervision/rust/src/sources.rs`
  (l.115-163, since `7ad8424d5a`), registered in `apps/fgos/src/wiring/supervision.rs` (l.4144-4200, with a cap block
  that counts its planners for the standing-orders source). `discussion_source.rs` is no longer the keeper source: it
  is the `fgos.discussion.status` observe record source (`apps/fgos/src/wiring/metrics_sources.rs`) and the `settled()`
  reader that the standing-orders source also uses. It stays.
- `admit_ready`'s lead start is `ports.start.start("lead", &name)` in `wake.rs` l.669.
- The `plans` source (`sources::Plans`) already projects a `lead` role need for every running plan whose lead is not
  live, and the keeper starts any role need (`wake.rs` l.317).
- `src/session-host/head-start.mjs` is gone (HNR); nothing Node is touched.
- The fast-lane door's lead start (`wiring/supervision.rs` l.5128) stays (plan non-goal).

## Inputs
- Phase 5 on main: `workflow-cases` carries item records with `needs: {kind: role, ref: planner}` for a settled
  discussion and `{kind: role, ref: lead}` for a ready plan.
- `packages/supervision/rust/src/{sources.rs,wake.rs,keeper.rs}`, `apps/fgos/src/wiring/supervision.rs`
  (`claim_planner` l.1276+, players start, the sources block), `core/config-standard/watcher.yaml`
  (`schedulingSources`), `core/config-schema/watcher.schema.yaml` (read only: confirm the list is free-form).
- Tests: `packages/supervision/rust/tests/{sources.rs,standing_order_source.rs,keeper.rs,wake.rs}`,
  `apps/fgos/tests/supervision_verbs.rs`.
- `core/skills/fgos-supervisor/SKILL.md` (settled-discussion planner start; the standing-order step planner stays).

## Footprint
`packages/supervision/rust/src/sources.rs`, `packages/supervision/rust/src/wake.rs`, `packages/supervision/rust/tests/**`,
`apps/fgos/src/wiring/supervision.rs`, `apps/fgos/tests/supervision_verbs.rs`, `core/config-standard/watcher.yaml`,
`packages/git/contracts/mutation-census.v1.json` (regenerated), `core/skills/fgos-supervisor/**` and its rendered
copies, `changelog.d/261216-handoffs-through-workflow-seam.md`.

## Steps
1. The keeper's `workflow-cases` read passes the open items into `workflow_records` (phase 5 left it passing none).
   A planner
   record keeps the cross-machine `claim-planner` claim as its start-time guard and one round (`maxRounds: 1`), as
   `sources::Discussions` did.
2. One lead start per admitted plan. The seam's `plan:ready` record is held until admission writes `running` (the
   keeper's `Resolver::start_hold`, or the record keyed to the same `(item, step)` the `plans` source uses); pick one
   and state it in the commit. Admission first, start second, never a lead for an unadmitted plan, never two starts.
3. `admit_ready`: keep admission (picking `ready`, footprint, budgets, capacity, writing `running`/`lead`/`base`);
   delete its `ports.start.start("lead", …)` call and the `start-failed` branch it owns.
4. Delete `sources::Discussions`, its registration and its cap block in `wiring/supervision.rs`, and `discussions`
   from `watcher.schedulingSources` in `core/config-standard/watcher.yaml`. Keep `discussion_source.rs` and the
   standing-orders source (a different flow).
5. Remove the settled-discussion → planner start from `core/skills/fgos-supervisor/SKILL.md`; `npm run build:skills`.
6. Tests: retire the `Discussions` cases in `tests/sources.rs` and the cap interplay in
   `tests/standing_order_source.rs`; their owning proof moves to one keeper test fed with item records: a settled
   discussion and an admitted ready plan each yield exactly one start; an unadmitted ready plan yields none. Name the
   retired tests and the new owner in the commit (design principle 8). Regenerate the mutation census.
7. `changelog.d/261216-handoffs-through-workflow-seam.md` (the `discussions` scheduling source name is gone).

## Verify
`cargo test -p fgos-supervision`, `cargo test -p fgos --test supervision_verbs`;
`rg -n "struct Discussions|sources::Discussions|start\(\"lead\"" packages/supervision apps/fgos/src` returns nothing;
closing gate shows no new red.

## Rollback
Revert the commit (no state outside the worktree changes; discussions keep their frontmatter).
