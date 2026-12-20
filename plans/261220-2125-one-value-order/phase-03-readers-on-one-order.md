# Phase 03: Every reader on the one order

Capability: `code:implement`. Criteria 1 (wiring), 4, 5. Decisions: VO-D2 (readers only filter; old bodies deleted in
the same change, L10), VO-D3 (query lens), VO-D15 (the host feeds question and friction signals).

## Inputs

- Phase 02's `value.rs` API.
- Callers: `packages/supervision/rust/src/wake.rs` (two `pull_order` calls, `PullFacts`),
  `apps/fgos/src/wiring/supervision.rs` (`fn work`), `apps/fgos/src/wiring/backlog_door.rs` (`query ready`,
  `query order`), `apps/fgos/src/wiring/backlog_host.rs`; route and manifest entries for `backlog query` in
  `packages/host-runtime/contracts/command-{routes,manifest}.json`; contract `packages/work-item/contracts/backlog-door.v1.json`.
- Readers of friction (`packages/observe/rust/src/friction.rs`) and owner questions (`packages/questions`), and how a
  `plan:`/`discussion:` ref reaches a row through `source` (`plan_items` in `pull_order.rs`, `discussion_source.rs`).
- `docs/platform/supervision/spec.md` (pull order section), `docs/platform/work-state/spec.md` (`ready` v2 text).

## Footprint

`packages/supervision/rust/src/pull_order.rs`, `packages/supervision/rust/src/wake.rs`,
`packages/supervision/rust/tests/pull_order.rs`, `packages/supervision/rust/tests/wake.rs`,
`apps/fgos/src/wiring/backlog_door.rs`, `apps/fgos/src/wiring/backlog_host.rs`, `apps/fgos/src/wiring/supervision.rs`,
`apps/fgos/src/wiring/value_signals.rs`, `apps/fgos/src/wiring/mod.rs`, `apps/fgos/tests/backlog_door.rs`,
`packages/host-runtime/contracts/command-routes.json`, `packages/host-runtime/contracts/command-manifest.json`,
`packages/work-item/contracts/backlog-door.v1.json`, `docs/platform/supervision/spec.md`,
`docs/platform/work-state/spec.md`, `changelog.d/261220-2127-one-value-order.md`.

## Steps

1. `apps/fgos/src/wiring/value_signals.rs`: read open owner questions and friction records, resolve each ref to row ids
   (directly, or through the `source` of the plan or discussion it names), and return them as `Signal` values in time
   order. One adapter, used by both the backlog door and the supervision host.
2. Supervision: `pull_order` becomes a thin call of the owner lens with the ceiling filter; delete its old body, keep
   `Pull`, `Why` (now the work-item reason type, re-exported or replaced at every caller), `plan_items`,
   `admissible`, `commitment_hold`, `admission_order`, `preparation`. `wake.rs` (`admit_ready`, `report_pull`) and the
   workflow seam `preparation_pull` in `apps/fgos/src/wiring/supervision.rs` (read by `keeper_workflow_cases` and,
   through `collect`, by `records` in `apps/fgos/src/wiring/workflow.rs`) pass the same flow facts and the signals of
   `value_signals.rs`; keep the seam's in-file test
   `the_seam_is_fed_each_ready_plan_then_the_preparation_pull_with_each_items_work_type_and_ceiling` green with every
   assertion. Run GitNexus `impact` on `pull_order` before editing (last measured HIGH, 9 dependents).
3. `backlog query ready`: the owner lens with the `todo` / dependencies met / `notBefore` / ceiling filter; delete the
   `created` sort in `query/ready.rs`. `what_if` stays: `fgos backlog query what-if` reads it
   (`apps/fgos/src/wiring/backlog_door.rs`); only the old `pull_order` call of it goes.
4. `backlog query order`: the lens over every open non-goal item, each row with its dependency layer (from today's
   `order`), vector and reasons; flags `--lens <code,code,...>`, `--area`, `--component`, `--domain`, `--stage`; no
   write. Update route, manifest and the door contract; the schema drift test must list them.
5. Tests: the admission and preparation cases left in `packages/supervision/rust/tests/pull_order.rs` run on the new
   call; one wiring proof in `wake.rs` tests that admission follows the lens; one in `apps/fgos/tests/backlog_door.rs`
   that `ready` and `order` give the same relative order and print reasons.
6. Specs: rewrite the pull order section of the supervision spec and the `ready` order text of the work-state spec to
   the owner lens; one decision-history entry each (VO-D2, VO-D3, VO-D7, VO-D15). Changelog fragment
   `changelog.d/261220-2127-one-value-order.md` (`- Changed:`).

## Verify

`cargo test -p fgos-supervision` (aggregate target; `pull_order::` and `wake::` select the suites),
`cargo test -p fgos --test backlog_door --test supervision_verbs` and `cargo test -p fgos --test all backlog_door_schema`,
`fgos coding authority check`, then `fgos coding test run --base <branch point>`. Pass: green; `rg -n "sort_by" packages/work-item/rust/src/query/ready.rs` finds no `created` sort.

## Rollback

Revert the phase commit; phase 02's module stays unused.
