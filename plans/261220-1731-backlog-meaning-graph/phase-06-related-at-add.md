# Phase 06: Related rows at add

Row: p-ma642qgxb6. Capability: `code:implement`. Decisions: D4, D5.

## Inputs

- `apps/fgos/src/wiring/backlog_host.rs` (`add_env`, the near search through `nearest_rows`), `backlog_door.rs` (the
  add answer), the add answer in `packages/work-item/contracts/backlog-door.v1.json`.
- Phase 05's `query::suggest`; phase 03's recall table (which k to read).
- For the debt-ok area suggestion: the `authority` space in `packages/semantic-search/spaces.v1.json` and the area
  vocabulary of the work-item record.

## Footprint

`apps/fgos/src/wiring/backlog_host.rs`, `apps/fgos/src/wiring/backlog_door.rs`,
`packages/work-item/contracts/backlog-door.v1.json`, `apps/fgos/tests/backlog_door.rs`.

## Steps

1. After a row is accepted, answer `related`: at most three rows, ranked by deterministic signal first, then by the
   near search's rank (hits it already computed below the advice floor, up to the k phase 03 picked), each with
   `{ id, title, reason }` where the reason is one line ("names p-x", "same parent", "meaning rank 2").
2. `backlog add` writes no edge itself; the adding agent decides (D4). The answer says so in one line.
3. If the search is unavailable, `related` carries only deterministic hits and a `searchUnavailable` note; the add
   never fails for it.
4. Area suggestion (criterion 9, debt-ok): if every area value is a component id, answer `suggestedArea` from the
   `authority` space for a row with no area; otherwise write the gap in the phase result as named debt.
5. Tests: one wiring proof in `apps/fgos/tests/backlog_door.rs` (related rows answered with reasons; no event besides
   the add).

## Delivered as (facts changed on main)

Phase 03's recall table is not yet in; `related` reads the near search's existing advice band (the hits at or above the advice floor, at most the search's own top), not a lower floor. Ids and directed phrases come from `query::mentions`, the same reader `query suggest` uses. "Same parent" does not apply at add (a new row has no parent). The area suggestion (criterion 9, debt-ok) is not done here: named debt, the area vocabulary is a free label today (see the add contract: `area is a free label`).

## Verify

`cargo test -p fgos --test backlog_door --test backlog_door_schema`, then `fgos coding test run --base <branch point>`.
Pass: green.

## Rollback

Revert the phase commit.
