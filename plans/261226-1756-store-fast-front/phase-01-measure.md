# Phase 1: Measure on real data

Capability: `code:implement`. Decisions: D1, §6.2, `{#task-measure}`.

## Inputs
- Discussion §3 "Công nghệ có sẵn", `{#measures}`, `{#queue}`; criteria 1, 4, 15, 16 of `plan.md`.
- `packages/event-store/rust/src/{read,order,checkpoint}.rs`; `packages/execution/engine/src/credentials/sqlite.rs` (how
  this repository links SQLite).
- Real data: fetch `refs/fgos/events/*` and `refs/fgos/remotes/origin/events/*` of the main checkout into a scratch
  repository. Never open or copy the live store's own directory for writing.

## Files
`reports/measure/**` only: a small Cargo project outside the workspace, and `reports/measure/results.md`.

## Steps
1. Split the time of one ledger open today by step: git ref checks, checkpoint load, ordering, fold, file write.
2. Load the real events into SQLite (WAL, `synchronous=FULL`, `rusqlite` 0.41.1) with the event envelope as columns and
   state rows with declared, indexed fields.
3. Measure criterion 1 and 15 at the real size and at double size; state p50, p95 and the machine's load beside each.
4. Measure criterion 16: eight processes, 150 writes each, once bare and once behind a `holder-lock` queue lock; report the
   longest wait.
5. Kill the writer between write and commit, 200 times; check integrity and that every acknowledged event is there.
6. Measure one full refold of the largest ordered ledger (`project:work-item`).
7. Open the database for reading on a read-only mount, with and without its `-wal` and `-shm` files, and record which works.
8. Time a whole conversion of the real history: read, copy, compare counts and hashes. Writers wait at most 5 s for
   `event-append` today, so a longer conversion must say so to phase 9.
9. Write `results.md`: number, target, verdict per criterion, and what was not measured (power loss, macOS, Windows).

Keep each run near a minute and run no two timing runs at once, because they would distort each other.

## Verify
`cargo run --release --manifest-path plans/261226-1756-store-fast-front/reports/measure/Cargo.toml` prints the table. Pass:
criteria 1, 15 and 16 are met. A miss stops the plan with an owner question (Beyond the rule); it is not a reason to pick
another library.

## Rollback
Delete `reports/measure/`.
