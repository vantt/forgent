# Phase 5: Seam in the scheduling projection

Honors DB3 (the selector lives in the engine's scheduling projection; the supervisor only triggers) and DB5
(ceiling is one condition in the selector; past it, no record and "stopped at ceiling", no error, no question).

Re-planned 2026-12-16: no longer parked. Set A's record is on main (`261125-2137` done): `Item` carries `work_type`,
artifacts with `status`, `stage` and `ceiling` (`packages/work-item/rust/src/model/item.rs`), and stage derivation
already clamps at the ceiling (`model/stage.rs` `Derived.clamped`, `query/ready.rs` `past_ceiling`). The projection is
Rust since HNR 3e (`0c485b93e0`, land point 1): `packages/workflow/rust/src/records.rs` `workflow_records`, read in
process by the keeper (`apps/fgos/src/wiring/supervision.rs` l.4101) and by `fgos workflow records`.

## Inputs
- `packages/workflow/rust/src/records.rs` (`records_of_case`, `workflow_records`: `{ records, closedItems }`).
- `packages/supervision/rust/src/keeper.rs` `Record`, `Need` and `sources.rs` `WorkflowCases`: both
  `deny_unknown_fields`, so nothing new rides on a record or on the answer (no contract change); the contract is
  `packages/supervision/contracts/scheduling-record.v1.json`.
- Phase 4's route table reader and phase 3's workflow `input`/`runner`.
- The work-item door's read side in the host (`apps/fgos/src/wiring/backlog_host.rs`, `backlog_door.rs`), to read
  open items for the wiring.

## Footprint
`packages/workflow/rust/src/records.rs`, `packages/workflow/rust/tests/projection.rs`, `apps/fgos/src/wiring/workflow.rs`,
`apps/fgos/tests/workflow_verbs.rs`, `apps/fgos/src/wiring/supervision.rs` (the `workflow_records` call signature only),
`packages/work-item/rust/src/render/item.rs`, `packages/work-item/rust/tests/**`.

## Steps
1. In `records.rs`, a pure `records_of_item(item: &ItemFacts, routes, catalog) -> Vec<Value>` beside
   `records_of_case`. `ItemFacts` is a plain struct of the workflow crate (`id`, `work_type`, latest artifact and its
   status, current root stage, `ceiling`); the crate does not import `fgos-work-item` (T6 under T8).
2. Look up `routes[work_type] ?? routes["*"]` at `"<artifact>:<status>"`.
3. Ceiling first: if the first stage of the next workflow is past `ceiling` on the root stage list, emit no record.
   The stage a workflow enters is the root stage named by its `input` (discover → `discover`, shape → `exploring`,
   plan → `plan`, deliver → `execute`, retro → `retrospective`, cleanup → `cleanup`), declared in the workflow file
   (phase 3) rather than inferred.
4. One `should`, no `mayInstead`, runner `role` → `{ item, step: <workflow id>, needs: { kind: "role", ref: <role>,
   maxRounds: <runner.maxRounds when set> } }`. The keeper already stops starting at the cap (`keeper.rs:228`); this
   is harvest row 14 (the old visit cap) carried as data;
   runner `case` → `needs: { kind: "capability", ref }` as case records do today.
5. Several routes, `mayInstead`, or no row → `{ item, step: "next-workflow" }` with no `needs` (judgement); the
   supervisor reads the listed routes from the table. Never guess.
6. Wiring: `workflow_records` takes the item facts as an argument. `fgos workflow records` (`wiring/workflow.rs`)
   reads open items through the work-item door and passes them in, so the seam's records are visible and testable.
   The keeper's call (`wiring/supervision.rs` l.4101) passes no items in this commit, so the keeper's behaviour is
   unchanged until phase 6 switches it in the same commit that deletes the old hand-offs (DB6: no shim, no double
   start). The engine still knows no portfolio: it decides one item from that item's facts.
7. "Stopped at ceiling": the item display shows it when the derived stage is clamped. Reuse `Derived.clamped`; if
   `render/item.rs` does not render it, add the one line there with its test in `packages/work-item/rust/tests/`.
8. Tests in `packages/workflow/rust/tests/projection.rs` (owning proof of the projection): one-route role record, with `needs.maxRounds` copied from `runner.maxRounds`;
   one-route case record; several routes → judgement; no row → judgement; past ceiling → no record; DB7 new items
   (`discoveredFrom`) yield no chained record; `bug` row wins over `*`.

## Verify
`cargo test -p fgos-workflow --test projection`, `cargo test -p fgos-work-item`, `cargo test -p fgos --test workflow_verbs`;
closing gate shows no new red.

## Rollback
Revert the commit.
