# Putting a pruned ledger back on git is deferred (row p-afz72h3hic)

## Owner decision, 2026-12-28

Do not prune git-kept ledgers for now. `project:allocation` stays on git with `keep: forever`. Fix sync cost
for long history first. Come back to pruning right after the
sync speed release, starting with a design the owner approves (owner, 15:24 the same day). This replaces
the earlier "keep on git, prune to 7 days" decision of the same day, which the store cannot do: a pruned
ledger can have no durable place (`packages/store/rust/core/src/declaration.rs`).

## The unlanded branch

Local branch `store/pruned-ledger-to-git` (fix commit `acf6574222`, on `fg-server2` only). Do not land it as is.

1. A clone on an older release that stored the carriers as unknown events never applies them, also after it
   is upgraded (reproduced).
2. A clone that keeps the ledger on git can stop publishing altogether (`store-gap: written after events the
   place lacks`) once carriers reach it before its own events are pushed (reproduced).
3. It allows only a manual cycle (off git, prune, back on git), not pruning on a schedule.
4. Each cycle sends the whole floor again, so repeated cycles grow the store quadratically (measured: about
   10 MB of carriers after 30 daily cycles at 200 events a day).

It also leaves an `unused_mut` warning in `open/src/transfer.rs` that the workspace clippy gate refuses.

## What holds today

No ledger declares a retention, so nothing is pruned and nothing needs this branch.
