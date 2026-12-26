# Phase 1: SQLite on real data

Measured 2026-12-26, 21:08 to 22:17. SQLite from `libsqlite3-sys` 0.39.1 (bundled), `rusqlite` 0.41.1, WAL,
`synchronous=FULL`, ext4 on NVMe, Linux, 24 cores. About 66,000 events fetched from the event refs, their origin
mirrors and the legacy ref into a scratch repository; only counts and times are recorded here.

The host was never idle (one-minute load under 4): every number was taken at a load between 7 and 68. Loads are written as
`start..end`. A target met under load is met; a miss under load is **not judged**.

```bash
cargo run --release --manifest-path plans/261226-1756-store-fast-front/reports/measure/Cargo.toml           # all steps
cargo run --release --manifest-path plans/261226-1756-store-fast-front/reports/measure/Cargo.toml -- again  # 8, 3, 4 x3
```

Scratch data goes to `scratch/` beside the project (or `STORE_MEASURE_DIR`), not to `/tmp`: `/tmp` is memory on this host,
where a sync costs nothing. A run removes its own scratch directory.

## Verdicts

| Number | Target | Measured | Load | Verdict |
|---|---|---|---|---|
| Criterion 1, p95 of the kept-state read, both sets | < 100 ms | medians 10 to 81 ms in every run, real and doubled | 7..59 | met |
| Criterion 1, work items, history doubled, growth | <= 10% | -4.6% (run 3; also +30.8%, +11.0%) | 21..10 | met, weak proof |
| Criterion 1, supervision queue, history doubled, growth | <= 10% | -33.2% (run 2; also +68.0%, +23.4%) | 20..35 | met, weak proof |
| Criterion 15, work items, closed doubled, growth | <= 10% | -18.8% (run 3; also +43.5%, +39.5%) | 10..8 | met, weak proof |
| Criterion 15, supervision queue, closed doubled, growth | <= 10% | -5.3% (run 2), +7.1% (run 3); also +383% on an empty result | 35..33, 18..18 | met, weak proof |
| Criterion 16, eight writers behind the queue lock: events there | 1200 of 1200 | 1200 of 1200, 0 failed, in all 5 runs | 11..67 | met |
| Criterion 16, same run: no wait over 1 s | < 1000 ms | longest write 5.7, 9.5, 6.7, 8.3, 7.6 s | 11..67 | **not judged (missed in 5 of 5 runs)** |
| Criterion 16, export equals source | byte for byte | 66,059 of 66,059 events and the legacy files, with and without the legacy ref | 8..17 | met |

"Weak proof": the runs of one size differ by far more than 10% (13% to 1482%) even at the most reads a run takes
(1000, or what fits about 90 s), so the step's condition for judging growth was not reached. A "met" under this noise says
no growth is visible, not that growth is under 10%. Phase 23 has to measure growth on an idle host. The read takes only
the state rows, so history size has no path to it beyond the size of the file.

## Criterion 16: the wait

The queue lock is `fgos-holder-lock`. Its wait is a poll with a pause that doubles from 1 ms to 10 ms (`lock_until` in
`packages/holder-lock/rust/src/port.rs`), so it keeps no order among waiters. A writer that releases and asks again at once
can win over the ones that sleep. That reading of the code fits the numbers: all 1200 writes end in 9 to 14 s, p99 is
between 83 ms and 2.1 s, and single writers wait 6 to 10 s. It is an inference, not a proof that the miss stays on an idle
host. Phase 6 step 3 builds this lock, so it should not assume a lock of this kind bounds the wait.

| Run | Behind the queue lock: longest, p99 | Bare (reported only): longest, p99 | Load |
|---|---|---|---|
| 1 | 5731 ms, 2143 ms | 9752 ms, 951 ms | 59..68 |
| 2 | 9523 ms, 1705 ms | 8747 ms, 34 ms | 33..26 |
| 3a | 6716 ms, 83 ms | 8644 ms, 22 ms | 18..15 |
| 3b | 8346 ms, 476 ms | 8446 ms, 16 ms | 15..12 |
| 3c | 7601 ms, 1161 ms | 8971 ms, 36 ms | 12..11 |

## Growth runs

Median of five p95 values, real -> doubled. Rows: 1,944 work items (690 open), 17,619 to 17,634 raised supervision
entries (0 to 3 open). Database 81.9 MB, 153.8 MB with history doubled. The open-entry query searches the index
`state_open`.

| Run | Set, doubled | p95 | Growth | Scatter | Reads | Load |
|---|---|---|---|---|---|---|
| 1 | work, history | 33.24 -> 43.48 ms | +30.8% | 886% | 386 | 15..23 |
| 1 | work, closed | 13.04 -> 18.70 ms | +43.5% | 100% | 403 | 27..24 |
| 1 | queue, history | 50.09 -> 84.16 ms | +68.0% | 929% | 200 | 24..45 |
| 1 | queue, closed (0 rows) | 1.32 -> 6.39 ms | +383% | 1482% | 1000 | 54..59 |
| 2 | work, history | 26.62 -> 29.54 ms | +11.0% | 193% | 786 | 8..29 |
| 2 | work, closed | 11.17 -> 15.57 ms | +39.5% | 307% | 575 | 27..20 |
| 2 | queue, history | 80.61 -> 53.82 ms | -33.2% | 452% | 200 | 20..35 |
| 2 | queue, closed (0 rows) | 0.21 -> 0.20 ms | -5.3% | 48% | 1000 | 35..33 |
| 3 | work, history | 10.77 -> 10.27 ms | -4.6% | 77% | 791 | 21..10 |
| 3 | work, closed | 5.20 -> 4.22 ms | -18.8% | 136% | 1000 | 10..8 |
| 3 | queue, history | 30.99 -> 38.24 ms | +23.4% | 258% | 200 | 8..18 |
| 3 | queue, closed (3 rows) | 0.113 -> 0.122 ms | +7.1% | 13% | 1000 | 18 |

## Today's whole read

Crate functions, one fresh process per sample, median of 3. `cold` walks from zero, `warm` continues from a checkpoint.

| Ledger | Legacy ref | Events | Cold, run 1 / run 2 | Warm, run 1 / run 2 | Load |
|---|---|---|---|---|---|
| project | with | 47,686 + 33,718 legacy | 17.2 / 23.3 s | 1158 / 1042 ms | 9..20 |
| project | without | 47,686 | 19.8 / 14.3 s | 1703 / 656 ms | 12..15 |
| project:work-item | with | 7,714 | 20.8 / 13.9 s | 173 / 227 ms | 12..16 |
| project:work-item | without | 7,714 | 20.0 / 15.2 s | 175 / 150 ms | 8..16 |

Parts of the warm read, from a copy of the crate's logic (`checkpoint::load` and `store` are private), run 1, `project` /
`project:work-item`: git ref listing 16 / 8 ms; checkpoint load (copy) 160 / 35 ms; ordering, validation and concurrent
pairs (copy) 473 / 90 ms; fold 44 / 36 ms; file write (copy) 176 / 52 ms. The `project` fold is a stand-in.

## Full refold from SQLite

Median of 3: `project` (47,686 events, stand-in fold that reads every payload) 85 and 91 ms; `project:work-item` (7,714
events, the owner's public `View`) 60 and 75 ms. Load 31 to 55.

## Killed writer

200 kills between write and commit, twice: 0 integrity failures, 0 checks missing an acknowledged event, 0 checks showing
an uncommitted row.

## Conversion (tell phase 24)

| Legacy ref | Whole | Read and verify | Copy | Export and compare | Load |
|---|---|---|---|---|---|
| with (33,718 legacy events read) | 93 s | 92 s | 0.7 s | 0.3 s | 8 |
| without | 119 s | 118 s | 0.7 s | 0.3 s | 17 |

Other runs took 101 s (without) and 136 and 139 s (with) by the same parts (load 7..29). Writers wait at most 5 s for `event-append` today, so
**a conversion under that wait does not fit**. Nearly all of the time is the crate's cold read, called once per ledger (six
ledgers). One shared read would likely be much shorter; that was not tried.

## Read-only mount

`unshare` is refused to a plain user here, exactly: `unshare: write failed /proc/self/uid_map: Operation not permitted`.
`bwrap --ro-bind` works, and the answers are:

| Files on the mount | Plain read-only open | `immutable=1` |
|---|---|---|
| database, `-wal`, `-shm` | works, sees the event that is only in the `-wal` | opens, but **silently misses** that event |
| database alone (checkpointed) | refused: `unable to open database file` | works |

So a reader on a read-only mount needs the plain open while `-wal` and `-shm` exist, and `immutable=1` only when they do
not. This does not decide the pass.

## Stand-ins and what was not measured

- The schema is a stand-in; so are the supervision queue's fold and the `project` refold. State rows come from the event
  refs' ledgers: the legacy history holds no supervision event, and its old `work.*` events are not part of
  `project:work-item`.
- The kept-state read has no lock, catch-up or git check in front of it.
- Not measured: an idle host, power loss, macOS, Windows, the real schema, other file systems, a conversion with writers
  running against it.

## Criterion 16: a first-come-first-served queue (2026-12-26/27)

The same workload (8 processes, 150 events each) three ways, in 10 interleaved rounds that start with a different variant
each time: (a) today's `fgos-holder-lock` queue lock, (b) bare, (c) a fair queue (`src/fair.rs`). Release build, ext4 on
NVMe, 24 cores, load 16 to 43. All 30 runs hold all 1200 events. Each copy of the database is synced before its run.

```bash
CARGO_TARGET_DIR=<target> cargo run --release --manifest-path plans/261226-1756-store-fast-front/reports/measure/Cargo.toml -- queue 10
CARGO_TARGET_DIR=<target> cargo run --release --manifest-path plans/261226-1756-store-fast-front/reports/measure/Cargo.toml -- queue-kills
```

**The fair queue.** Neither `flock(2)` (Linux man page), the macOS `flock` man page nor Linux `fs/locks.c` promises which
waiter gets a lock next (`locks.c` says the documentation does not require wake-up in blocking order). So the order does
not come from the kernel: each writer takes a numbered ticket file and locks it; it then waits for the lock of the next
lower ticket, so every lock has one waiter. A short guard lock covers taking the number. The kernel drops the locks of a
killed process; its successor removes the left ticket and goes on to the next lower one.

"Wait" is from asking to holding SQLite's write lock (queue and `BEGIN IMMEDIATE`). "In tx" is from there through commit.
All times in ms.

| Variant | Wait max | Wait p99 | Waits >= 1 s | In tx p99 / max | Commit max | Whole write max / p99 | Run total, median / max | Most writes overtaking one |
|---|---|---|---|---|---|---|---|---|
| (a) today's queue lock | 8452 | 1193 | 131 of 12000 | 15.9 / 106 | 106 | 8460 / 1201 | 9920 / 10742 | 1050 |
| (b) bare | 9739 | 8 | 84 of 12000 | 26.1 / 54 | 54 | 9747 / 41 | 10290 / 11209 | 1049 |
| (c) fair queue | 391 | 80 | 0 of 12000 | 15.9 / 334 | 333 | 400 / 89 | 10132 / 11190 | 7 |

- **(c) keeps every wait under 1 s** in all 10 rounds: 73 to 94 ms in 8 rounds, 205 and 391 ms in the other two.
- **Its tail is other writers' commits.** A wait is the up to 7 writes ahead. Of the 391 ms, 390 were commits (one commit
  took 333 ms: the disk or the host, not the queue); of the 205 ms, 200; of the usual 85 ms, about 80. Time with nobody
  holding the write lock was 1 to 4 ms.
- **The long waits of (a) and (b) are unfairness, not slow writes.** Their longest wait in each round is 5.5 to 9.7 s with
  no commit over 106 ms, and 600 to 1050 other writes passed the waiting one.
- **No throughput cost is visible**: median run 10.1 s against 9.9 and 10.3 s.
- The 7 "overtaking" writes of (c) are arrivals that passed each other at the guard lock, before they had a number. The
  guard is held for one directory listing and one file creation, but it is itself an unordered lock.
- The split of a wait into parts is approximate: a commit is stamped after it returns, so under load two writes' intervals
  can overlap (in some bare rows the commits add up to more than the wait).

| Round | (a) max wait | (b) max wait | (c) max wait | (c) commit max |
|---|---|---|---|---|
|  1 | 8156 | 7440 | 88 | 25 |
|  2 | 8069 | 9043 | 84 | 23 |
|  3 | 6023 | 8435 | 391 | 333 |
|  4 | 7871 | 8836 | 86 | 23 |
|  5 | 8303 | 8665 | 94 | 25 |
|  6 | 8452 | 9739 | 78 | 24 |
|  7 | 5490 | 8449 | 73 | 24 |
|  8 | 8266 | 8837 | 83 | 25 |
|  9 | 7087 | 8637 | 74 | 24 |
| 10 | 5786 | 7554 | 205 | 48 |

**Kill run** (`queue-kills`, every check passed). With a holder and three waiters: killing the middle waiter let nobody in
while the holder held; killing the holder then let the first and third in, in order, within 20 ms including the first one's
20 ms turn. A killed holder with a killed last waiter, and a killed guard holder, did not stop later arrivals. Then 1000
kills at random moments among 8 writers taking turns: 10,778 turns, 0 overlaps (checked by a second lock inside the turn),
0 turns out of arrival order, longest gap between turns 6 ms.

**Not measured.** An idle host; macOS or Windows (the design asks `flock` only for mutual exclusion and release on death,
but it was not run there); more than 8 writers (about 12 ms a write here, so by arithmetic near 80 queued writers reach
1 s); a wait with a deadline; a stopped, not killed, process (it holds up everyone behind it, also when it is only
waiting); writers that skip the queue; network file systems; power loss; the real schema.

The measure project follows the rename of the event store crate to `fgos-store`, without which it no longer built.
