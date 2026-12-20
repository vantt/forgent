# Phase 03: A record with no need says why

Rows: p-22ej6x7loc (all-parked plan raises needs-missing), p-5qreqhts4k (case-run hop raises needs-missing; its
second half, starting discovery, is named debt). Capability: `code:implement`.

## Inputs

- `packages/supervision/rust/src/keeper.rs`: `Record`, `decide` (the `else { (judgement("needs-missing"), ...) }`
  branch).
- `packages/supervision/rust/src/sources.rs`: the plans source's lead record (`needs: role.filter(|_|
  !all_parked(p))`).
- `packages/workflow/rust/src/records.rs` `records_of_item`: `runner["kind"] != "role"` returns
  `judgement(id)` (no needs); `domains/coding/workflows/{discover,retro,cleanup}.yaml` have `runner: { kind: case }`.
- `packages/supervision/contracts/scheduling-record.v1.json`: the record shape the keeper reads.
- `apps/fgos/src/wiring/supervision.rs` `keeper_form` (read only): how seam records are put in keeper form.

## Footprint

`packages/supervision/rust/src/keeper.rs`, `packages/supervision/rust/src/sources.rs`,
`packages/supervision/rust/tests/keeper.rs`, `packages/supervision/rust/tests/sources.rs`,
`packages/supervision/contracts/scheduling-record.v1.json`, `packages/workflow/rust/src/records.rs`,
`packages/workflow/rust/tests/projection.rs`, `changelog.d/261220-1401-keeper-holds-not-judgements.md`.

## Steps

1. Add one optional field to the record (`hold`, a reason string) in `Record` and in
   `scheduling-record.v1.json`. A record with no `needs` and a `hold` decides `Action::Hold` with that reason; a
   record with neither still raises `needs-missing`.
2. The plans source sets `hold: "all-parked"` on an all-parked running plan's lead record; an unnamed lead (no role)
   keeps no `hold`.
3. `records_of_item` gives a case-run hop `{ item, step, hold: "case-runner:<ref>" }`; the several-routes and
   `mayInstead` judgement records are unchanged.
4. Tests: keeper (hold record holds, no raise; no-needs-no-hold still raises), sources (all-parked lead record carries
   the hold; unnamed lead does not), projection (a case-run route gives the hold record).
5. Changelog fragment (`- Fixed:`).

## Verify

`cargo test -p fgos-supervision` (keeper, sources) and `cargo test -p fgos-workflow --test projection` pass;
`fgos coding test run --base 466741509ac81b8a6755d415369230906cdc61e5` green.

## Rollback

Revert the phase commit.
