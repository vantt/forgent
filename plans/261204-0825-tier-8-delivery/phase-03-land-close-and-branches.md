# Phase 3: The land door closes only what is done and deletes what it merged

Parked: lane-pool-full, every code:implement unit refused start on 2026-12-04 (event e70b360f6a22eccc); lifts: supervisor

Capability: `code:implement`. Wave 1. Rows: `p-eiach6wsc2`, `p-c34xgdfike`. Land it early: phase 11 closes this plan
through the land door.

## Inputs

- `plan.md` Outcome 3, criterion 4; the two rows (Done when).
- `packages/supervision/rust/src/land.rs` near 2746-2809 `close_cited_items` / `close_cited_items_in` (reads the plan's
  `source` list and sets every cited row not done to done).
- The Git door `packages/git/rust/src/refs.rs` near 745 `delete_ref`; `land.rs` has no branch deletion today.
- Test: `packages/supervision/rust/tests/land.rs`.

## Files it may write

`packages/supervision/rust/src/land.rs`, `packages/supervision/rust/tests/land.rs`, and its report.

## Steps

1. Let a plan close leave a source row open when the row or the plan says it stays open (choose the marker the
   closing reports already use, or refuse and name the rows); one test owns it.
2. After a phase branch lands and its tip is on main, delete it through the Git door; report a branch with commits not
   on main instead of deleting it. One test owns both cases. Log the deleted tip so it can be recreated.
3. Use the Git crate's existing door; add nothing to `packages/git`.

## Verify

`cargo test -p fgos-supervision --test land`. Pass condition: criterion 4.

## Rollback

Revert the phase's merge commit.
