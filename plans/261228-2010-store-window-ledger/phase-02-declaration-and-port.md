# Phase 2: declaration and the window port

## Context
Fixes the contracts so phases 3 and 4 can run in parallel.
- `packages/store/contracts/ledger-declaration.schema.v1.json`, `core/src/declaration.rs`.
- `core/src/ports/durable.rs` (`DurablePlace`, `Batch`, `Refusal`), `core/src/floor.rs` (`Floor`).

## Files owned
The schema; `core/src/declaration.rs`; `core/src/ports/window.rs` (new), `ports/mod.rs`; `core/src/lib.rs` (also adds
the empty `window` module phase 3 fills); `core/tests/declaration.rs`, `core/tests/all.rs`.

## Steps
1. Schema: `durable` gains `git-window`; `period` is an integer 1..keep, only with `git-window`; `git-window` requires
   integer `keep`, `state: mergeable`, at least one fold, and a `project:<name>` ledger (the bare `project` is refused,
   its name is the slug).
2. Declarations: such a ledger's `LedgerPolicy` is `none, forever, mergeable` (the recorded form; `LedgerPolicy` and
   `Durable` do not change, so no older release sees a new value). The window itself (`days`, `period`, default days)
   is answered by one accessor on `Declarations`.
3. Two documents declaring one ledger must agree on the window too. `override_ledger` refuses a window ledger
   (`store.ledgers` is read by older releases).
4. Port, smallest set the rules need: list window refs of a ledger (slug, end day, machine id, tip) from origin and
   mirrors; read one ref as snapshot plus events; append to this machine's ref of one end day (first commit is the
   snapshot, no parent) and push; delete a ref on origin under a lease on the tip read, then locally and its mirror.
   No call under the store lock; `Err` never stops a local write (same promises as `DurablePlace`).
5. The ref name is one function in the port module: `<slug>.<end-day>.<machine-id>`; split from the left (slug and day
   hold no dot). Pure functions: end day of `now` for P; deletable when `today >= end + N`.

## Tests
`core/tests/declaration.rs`: each refusal; default period; recorded form equals `none, forever, mergeable`; a store
that recorded it and declares nothing neither pushes nor prunes. Name and day math: P=N, P<N, P not dividing N, both
day boundaries. `cargo test -p fgos-store-core`.

## Risk
The port shape proves wrong in phase 3 or 4: its owner is the controller; change it on the plan branch, tell both.

## Rollback
Nothing declares `git-window`; revert.
