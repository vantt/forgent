# Phase 04: Record a take that differs from the advice

Capability: `code:implement`. Criterion 9. Decisions: VO-D4 (the order only advises; taking is admission or
`backlog claim`), VO-D5 (a take other than the owner lens's top records advice, choice, why).

## Inputs

- The claim door: `apps/fgos/src/wiring/backlog_door.rs` (`claim`, `record_claim`), its model in
  `packages/work-item/rust/src/model/{event.rs,view.rs,artifact.rs}`; admission's claim in
  `packages/supervision/rust/src/wake.rs` (`record.claim(...)`).
- Phase 03's owner lens call and `value_signals.rs`.

## Footprint

`packages/work-item/rust/src/model/**`, `packages/work-item/rust/src/query/**`, `packages/work-item/rust/tests/**`,
`packages/work-item/contracts/**`, `apps/fgos/src/wiring/backlog_door.rs`, `apps/fgos/src/wiring/backlog_host.rs`,
`apps/fgos/tests/backlog_door.rs`, `packages/supervision/rust/src/wake.rs`, `packages/supervision/rust/tests/wake.rs`,
`packages/host-runtime/contracts/command-routes.json`, `packages/host-runtime/contracts/command-manifest.json`,
`docs/platform/work-state/spec.md`.

## Steps

1. Add an optional `deviation { advised, chosen, why }` to the claim event (`#[serde(default)]`). A pure function in
   `work-item` decides it: given the owner lens under the take's stage filter (`execute` for a plan, `plan` for a
   discussion) and the items the claimed artifact answers, no deviation when one of them is the lens's top item.
2. `fgos backlog claim <plan:dir|discussion:id>` computes the lens through the same host facts as phase 03. When the
   take deviates it needs `--why <text>`; without it the door refuses `deviation-why-required` and names the advised
   item, so the caller can retry or take that one. `--advance` and `--release` record nothing.
   The refusal is the owner's choice (2026-12-20, in the planner chat, option A over "record `why: not given`"):
   every deviation carries a reason, because those reasons are the data that re-checks the order of the six criteria.
3. Admission passes its own why (`admitted-order:<reason code of the admitted plan's item>`), so a supervisor take never
   needs a person.
4. `fgos backlog query deviations [--since <ts>]` lists the recorded deviations, read only.
5. Tests: model cases (top take records none; other take records one with all three parts; `--advance` none); one door
   wiring proof; one admission proof in `packages/supervision/rust/tests/wake.rs`.
6. Work-state spec: the deviation fact and the query; decision-history entry for VO-D5.

## Verify

`cargo test -p fgos-work-item`, `cargo test -p fgos-supervision wake::`, `cargo test -p fgos --test backlog_door` and
`cargo test -p fgos --test all backlog_door_schema`, then `fgos coding test run --base <branch point>`. Pass: green.

## Rollback

Revert the phase commit; claims written meanwhile keep a defaulted, ignored field.
