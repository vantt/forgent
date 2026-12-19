# Phase 03: The keeper's idle verdict says why

Row: p-7b6bx27ggp (the trace its Notes ask for; the live proof is phase 09). Capability: `code:implement`.

## Inputs

- `packages/supervision/rust/src/standing_order_source.rs`: `Standing::Idle(_)` becomes `vec![]`; `Idle::reason()`
  (`at-cap`, `no-order`, ...) is read nowhere.
- `packages/supervision/rust/src/keeper.rs` (read only): which supervisor record the keeper tick already writes.
- `packages/supervision/rust/tests/standing_order_source.rs`.

## Footprint

`packages/supervision/rust/src/standing_order_source.rs`, `packages/supervision/rust/tests/standing_order_source.rs`.

## Steps

1. Carry the Idle reason out of the source onto the record the keeper tick already writes (an attribute on the
   existing span or record, no new kind, no new event). If no such record exists in the source's reach, stop and
   record the remainder as named debt (criterion 13 is `debt-ok`).
2. Test: an at-cap standing order yields the reason `at-cap` on that record; a missing order yields `no-order`.

## Verify

`cargo test -p fgos-supervision --test standing_order_source` pass; `fgos coding test run --base 3522026328881c74ff2a172ebac660c2f5d16403` green.

## Rollback

Revert the phase commit.
