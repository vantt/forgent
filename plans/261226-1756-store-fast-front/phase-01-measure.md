# Phase 1: Measure on real data

Capability: `code:implement`. Decisions: D1, §6.2, `{#task-measure}`.

A pass says that SQLite is fast enough and keeps every byte, on real events in a stand-in schema. It does not close criteria 1,
15 and 16: phase 23 measures those again on the shipped code.

## Inputs
- Discussion §3 "Công nghệ có sẵn", `{#measures}`, `{#queue}`; criteria 1, 4, 15, 16 of `plan.md`.
- `packages/event-store/rust/src/{read,order,checkpoint}.rs` (`packages/store/rust/store/src` once phase 2 is merged);
  `packages/execution/engine/src/credentials/sqlite.rs` (how this repository links SQLite).
- Real data: fetch `refs/fgos/events/*`, `refs/fgos/remotes/origin/events/*` and `refs/fgos/legacy` of the main checkout into a
  scratch repository; a read of `project` also reads the legacy ref. Never open or copy the live store's own directory for writing.
- The legacy history is read only when the commit at HEAD holds the file `.fgos/events`, which names the legacy ref. Without it the
  read returns no legacy event and no error; with it but without the ref the read refuses. So the scratch repository gets two
  commits: one with the main checkout's `.fgos/events`, for every run "with the legacy ref", and one without it, for every run "without".

## Files
`reports/measure/**` only: a small Cargo project outside the workspace and `reports/measure/results.md`. Its `Cargo.toml` has its own
`[workspace]` table, because the root manifest neither lists nor excludes this path; its own `.gitignore` leaves out the build
output, because the root one does not cover it. No real event content is committed. Start its `Cargo.lock` as a copy of the root one and
repeat the root `[patch.crates-io]` table with paths that fit; without either, the crates do not resolve offline.

## The data and the machine, fixed for every step
- **State rows.** One row per work item of `project:work-item` and one per raised entry of the supervision queue in `project`, taken
  from the real events, with status, area and open or closed as indexed fields. Report both counts.
- **History doubled** (criterion 1): every event once more under a second clone id, on the **same** items, so the state keeps its size.
- **Closed entries doubled** (criterion 15): every closed row once more under a new id; the open rows stay as they are.
- **Idle.** The one-minute load average is under 4 on this 24-core host, and it is written beside every number. A target met under a
  higher load is met; a target missed counts as a miss only when it is missed again while the machine is idle. If the machine does not get idle within a day, report the number as not judged and tell
  the lead; it is neither a pass nor a miss, and phase 6 waits for the verdict.

## Steps
1. Time today's whole read of one ledger through the crate's public functions, with and without the legacy ref. Its parts (git ref
   checks, checkpoint load, ordering, fold, file write) come from a copy of the logic inside this project, because
   `checkpoint::load` and `store` are private to the crate; label them as a copy.
2. Load the real events into SQLite (WAL, `synchronous=FULL`, `rusqlite` 0.41.1): the envelope as columns, the payload as its
   original bytes, and the state rows above.
3. Measure criteria 1 and 15 at the real size and at double size, for both sets of state rows; each set must pass. Take five runs of 200
   reads, alternating the two sizes, and judge the median of the five p95 values: under 100 ms, and the growth at most 10%, with no
   allowance for short times. If the runs of one size differ among themselves by more than 10%, take more reads per run before judging.
4. Measure eight processes writing 150 events each, behind a `holder-lock` queue lock and bare. **The run behind the queue lock is
   judged** against criterion 16 (every event there, no wait over 1 s), because phase 6 step 3 builds that one. The bare run is
   reported only; the discussion already saw 4.2 s there.
5. Kill the writer between write and commit, 200 times; check integrity and that every acknowledged event is there.
6. Measure a full refold of `project`, the largest ledger (36,632 events of this clone on 2026-12-26), and of `project:work-item`
   (4,127). Use the owner's own fold where it is public, else a stand-in that reads every payload, and say which.
7. Open the database for reading on a read-only mount, with and without its `-wal` and `-shm` files, and record which works. If the
   worker may not make such a mount, write down the exact refusal and tell the lead; it does not decide the pass.
8. Time a whole conversion of the real history, with and without the legacy ref: read, copy, compare counts and hashes. Then export
   every event from SQLite and compare it with its source **byte for byte**, the second half of criterion 16. Every run "with the
   legacy ref" prints how many legacy events it read and fails when that is zero. Writers wait at most
   5 s for `event-append` today, so a longer conversion must say so to phase 24.
9. Write `results.md`: number, target, load and verdict per criterion, and what was not measured (power loss, macOS, Windows, the
   real schema).

Keep each run near a minute and run no two timing runs at once, because they would distort each other.

## Verify
`cargo run --release --manifest-path plans/261226-1756-store-fast-front/reports/measure/Cargo.toml` prints the table. Pass: the targets
of criteria 1, 15 and 16 are met on the data above, criterion 16 by the run behind the queue lock and by the byte comparison. A miss
stops the plan with an owner question (Beyond the rule); it is not a reason to pick another library.

## Rollback
Delete `reports/measure/`.
