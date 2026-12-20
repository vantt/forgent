# Phase 05: Retire P1-P3; render backlog.md by the owner lens

Capability: `code:implement`. Criteria 1 (render), 10. Decision: VO-D10 (P1-P3 out of `backlog add` and plans; fast
lane stops copying; `plan-priority-changed` removed; history kept; P0 unchanged; P column shows P0 or the tier; the
table sorts by the value order).

## Inputs

- `DISCUSSION.md` §3 point 19 (a-g) for every known reader.
- Trace the rest (coding-footprint-tracing): run
  `rg -n "priority" --type rust -g '!target'`, `rg -n "P1|P2|P3" packages/*/contracts core/watcher core/skills domains/coding`,
  and `rg -n "plan-priority" -g '!plans/**'`. Known hits: `packages/work-item/contracts/{backlog-door.v1.json,work-item-vocabulary.v2.json,backlog-item.schema.v2.json,work-item-events.v1.json}`,
  `packages/supervision/contracts/plan-vocabulary.v1.json`, `packages/supervision/rust/src/{portfolio.rs,portfolio_verdict.rs,fast_lane.rs,wake.rs,supervisor.rs}`,
  `packages/work-item/rust/src/render/{index.rs,item.rs,diff.rs}`, `apps/fgos/src/wiring/{backlog_door.rs,backlog_host.rs,portfolio.rs,discovered_work.rs,questions.rs,migrate.rs,resource_check.rs,supervision.rs,observe_sources/*}`,
  `domains/coding/rust/src/plan/rules.rs`, `core/watcher/definitions/plan-priority-changed.query.json`,
  `core/skills/fgos-supervisor/SKILL.md`, `core/skills/_shared/plan-contract.md`. A hit outside this phase's
  footprint goes through `fgos supervisor widen`.
- Phase 03's owner lens; phase 01's `tier` fact.

## Footprint

`packages/work-item/rust/**`, `packages/work-item/contracts/**`, `packages/supervision/rust/**`,
`packages/supervision/contracts/plan-vocabulary.v1.json`, `apps/fgos/src/wiring/**`, `apps/fgos/tests/**`,
`domains/coding/rust/src/plan/rules.rs`, `domains/coding/rust/tests/plan_check.rs`,
`core/watcher/definitions/plan-priority-changed.query.json`, `core/skills/_shared/plan-contract.md`,
`core/skills/fgos-supervisor/SKILL.md`, `.agents/skills/**`, `plugins/fgOS/skills/**`,
`docs/platform/work-state/spec.md`, `docs/platform/supervision/spec.md`, `changelog.d/261220-2128-retire-p1-p3.md`.

## Steps

1. Item: `priority` holds only `P0` or the empty string; `backlog add` refuses P1-P3 with `priority-retired` and
   accepts none or `P0` (still only the secretary, `priority-owner-only` unchanged). The event field
   `Created.priority` stays a `String` (empty when none), so events written after this phase still parse under the
   code before it. Old events with P1-P3 fold to no priority; nothing in the store is rewritten.
2. Plans: `priority` is no longer required (`plan-priority-unknown` deleted in `portfolio.rs` and the coding plan
   rules); a plan that still has the line passes. The fast lane stops copying it. Delete `plan-priority-changed` from
   `CAPACITY_KINDS`, its watcher definition, the definitions test list and the supervisor skill line.
3. Render: `render_index` takes the row order from its caller instead of sorting; both callers
   (`apps/fgos/src/wiring/backlog_checkpoint.rs`, `apps/fgos/src/wiring/portfolio.rs`) compute the owner lens with the
   same facts the supervisor uses (flow targets from `fgos_supervision::pull_order::flow_targets`, incidents, and the
   signals of `value_signals.rs`), so criterion 1 holds for the render too. The P column shows `P0` or the item's
   tier, else blank. Item files render no P1-P3.
4. Contracts and plan contract: drop P1-P3 from the vocabularies and the door contract; in
   `core/skills/_shared/plan-contract.md` mark `priority` optional (`P0` only). Rebuild skills with
   `npm run build:skills` (hot generated files).
5. Specs: work-state rows #25 (`priority`), #26 (`intent`) and the `ready` v2 text; supervision "same priority" line;
   decision-history entry VO-D10 in both. Changelog fragment `changelog.d/261220-2128-retire-p1-p3.md` (`- Removed:`).
6. Re-run the three `rg` commands; every remaining hit is event history, an archived plan, or `P0`.

## Verify

`cargo test -p fgos-work-item -p fgos-supervision -p fgos-coding`, `cargo test -p fgos --test backlog_add --test
backlog_door --test backlog_checkpoint --test portfolio --test supervision_verbs`, `cargo test -p fgos --test all --
portfolio_check backlog_door_schema`, `fgos coding plan check --all`, `npm run build:skills`, then
`fgos coding test run --base <branch point>`. Pass: green; `plan check --all` reports no new error.

## Rollback

Revert the phase commit. Rows added meanwhile carry an empty `priority` string, which the code before this phase
parses (the event field never changed type); they render with an empty P column until a priority is set.
