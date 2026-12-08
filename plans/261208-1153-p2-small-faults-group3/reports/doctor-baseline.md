# Doctor baseline on the activated release (phase 4)

Measured 2026-12-08 16:08-16:15 on the activated release `sha256:ea6b6ada...b169` (optimised, stripped, plain `fgos` through
PATH), from the main checkout, each run under `systemd-run --user --scope -p MemoryMax=4G`, `fgos doctor --json`, exit 0 in
all runs (123 rows, `data.checks[].elapsedMs` carries each row's own time). No source edit, no scratch worktree, no build:
the counters the plan asked for were read from `strace` instead (see "How counted").

## Load context (record before each run)

| Run | Load average (1/5/15 min) at start | Root disk | Wall | Peak RSS | Sum of row times |
|---|---|---|---|---|---|
| 1 | 13.93 / 20.06 / 23.31 | 372 G used, 86 % | 106.3 s | 1.27 GB | 105.6 s |
| 2 | 7.02 / 15.94 / 21.49 | 372 G, 86 % | 59.8 s | 1.27 GB | 59.5 s |
| 3 | 5.74 / 13.93 / 20.44 | 372 G, 86 % | 57.3 s | 1.27 GB | 57.0 s |

Reliability: the host was heavily loaded (15-min load 20 and falling). Run 1 is not usable as a figure: it ran at load 14 with
a cold page cache (its first row alone took 26.8 s against 1.7 s later). Runs 2 and 3 are the figures to plan from
(about 57-60 s, load 6-7 and still falling), and even they carry noise (identity row 18.7 s then 10.8 s). Rows run
serially, so the sum of row times equals the wall time. Root disk was 363 G when the doctor the lead had started was running and 372 G
when mine began; something wrote about 9 GB in between, not by me. Memory: 1.27 GB peak, far under the 4 G cap
(the earlier 4 GB blow-up in `m0-doctor-memory.md` is not present on this release).

## Group times (ms from the rows' own `elapsedMs`)

| Group | Run 1 (cold, load 14) | Run 2 | Run 3 |
|---|---|---|---|
| git (6 rows) | 34 990 | 9 753 | 10 147 |
| identity (6 rows) | 23 060 | 18 698 | 10 822 |
| event-store (4 rows) | 12 975 | 11 785 | 13 898 |
| everything else (Node-bridged and the other Rust groups) | 34 562 | 19 235 | 22 086 |

Earlier umbrella figures (`m2-doctor-time.md`, dev build, load 12, event-store skipped): git 63 s, identity 22 s. On the
optimised build with a warm cache the git group is 10 s, identity 11-19 s.

## Ranked causes by seconds (runs 2 and 3, run 1 for the cold case)

| # | Cause | Seconds | Evidence |
|---|---|---|---|
| 1 | Shared-directory verification in `identity-shared-directory`: 1 925 `ssh-keygen` spawns (963 `-l -f`, 962 `-Y verify`, 24 `-y -f`), two spawns per entry | 10.8-18.7 (23.0 cold) | strace: one contiguous window of ssh-keygen spawns is the whole row. Standalone cost on this host is 2.6 ms per `-l` and 4.1 ms per `-Y verify`, so spawn plus verify is about 6.5 s idle; the row's remainder is load. |
| 2 | `Wal::scan` over the compacted ledger, run 8 times (about 1.6 s each warm, 15 s each under strace) | about 13 (8 x 1.6); the cold first scan was 26.8 s | strace: every one of 162 638-162 642 ledger entries is opened 8 times. Spread over five rows, so it shows as 1.7 to 3.3 s in each: `node-version-and-git` (1 scan, 1.7 s), `main-checkout-hook-wired` (2, 3.2 s), `git-repository-config` (2, 3.3 s), `git-operation-journal` (1, 1.7 s) and `event-store-open-root` (2, 3.2 s). Row timings are 1 : 2 : 2 : 1 : 2, matching the 8 passes (row-to-scan attribution is inferred from those timings, not from a call-site counter). |
| 3 | `event-store-machine-id` (it forces the event store's `status()` snapshot, cached for the later event-store rows) | 8.5-10.7 | row time only; not bisected below the row (not a ledger or ssh-keygen cost: those windows are accounted above). |
| 4 | `delivered-not-on-trunk` (bridged Node row): about 2 600 `git --no-replace-objects` runs each launched through `bwrap` (2 648 `bwrap` and 2 625 such `git` execs in the run) | 7.8-12.8 | strace exec counts and row time. The same 2 600-odd bwrap+git pairs run per doctor. |
| 5 | Other rows with a seconds-scale time (`models-served-by-cli` 1.8-4.1, `work-classification-vocabulary` 1.2-5.5, `blind-steps-use-proven-pools` about 1.8, `seat-binding-dry-bind` about 1.2) | each 1-4 | row times |

## Answers

(a) The git group's time is the ledger decode, not the directory read. `Wal::scan` calls `Wal::compacted(id)` on each of the
162 650 ledger files: an open, read, JSON decode and a `ledger_digest` check. Measured on this ledger with the cache warm:
listing the directory is 0.03 s, a stat of every entry 0.18 s, opening and reading every file 0.5 s (python, no decode);
one Rust scan totals about 1.6 s per the row times. So the directory read is about 2 % of a scan and the open+decode
about 98 %. Phase 5 can gain by decoding fewer entries per run (counts-only needs no decode, the one-scan-per-run
sharing the umbrella named) and not by a cheaper directory read.

(b) The identity group's largest cause is the `ssh-keygen` loop in `identity-shared-directory`: 1 925 spawns for 962
shared entries, 10.8-18.7 s warm (23.0 s cold), against 40 ms for the group's five other rows combined. It is about
one third of a doctor run. Verifying each entry costs two spawns; one spawn pair per entry is what phase 6 should remove
or cache.

(c) Yes: `Wal::scan` runs 8 times per doctor run (not once). Each ledger entry is opened exactly 8 times (162 638 entries
opened 8 times; the few that differ were written during the run), as 8 separate passes of 13-15 s each under strace,
back to back, all on one thread. They sit in five rows across two groups (git: 6 scans, event-store: 2). `Wal::compacted` therefore runs about
1.3 million times per doctor run (1 323 140 successful and failed ledger opens by `compacted`, counting its not-found probes of
the roughly 1 700 operation directories, 2 per directory per scan). One shared scan per run would cut about 11-12 s of the 57 s; skipping the decode when only counts
are wanted would cut nearly all of the 13 s.

## How counted

- Row timings: `data.checks[].elapsedMs` of three `fgos doctor --json` runs (`/tmp/.../scratchpad/doctor{1,2,3}.json`).
- Spawns, opens: one more run under `strace -f -ttt -e trace=execve,openat` (200 s wall under strace, 256 MB trace; the
  trace slows `openat`-heavy code about tenfold so its seconds are for ranking only, never for the absolute figures).
  Totals from it: `git` 2 671, `bwrap` 2 648, `ssh-keygen` 1 950 (successful execs), `herdr` 36. Opens under the ledger
  directory: 1 323 140 `openat` calls on its descriptor (8 passes, 162 638-162 642 entries each).
- Ledger size and directory timings: 162 653 entries, 52.3 MB, read with a stand-alone script (no writes).
- Not done: scratch `Wal::scan` / `Wal::compacted` counters and a timing patch. The plan permitted them only if needed; the strace passes
  and the rows' own timings answered all three questions without a 760 MB staged dev build or a load-distorting compile,
  so no scratch worktree was created and none needs removing.
- Not attributed: the exact call site that triggers each of the 8 scans (inferred from row timings, 1:2:2:1:2); the cause
  inside `event-store-machine-id` (row 3) and inside `delivered-not-on-trunk`.

## Planning notes for phases 5 and 6

- Phase 5 (git): share one `Wal::scan` per doctor run or use counts-only without decode; expected gain about 11 s of 57 s.
  The directory read is not the lever.
- Phase 6 (identity): remove the per-entry double `ssh-keygen` spawn (or cache verified entries by digest); expected gain
  about 7-15 s.
- Rows 3 and 4 (event-store status, bwrap+git in `delivered-not-on-trunk`) are the next two seconds-scale causes (8-13 s each) and
  are not covered by phases 5 or 6; name them to the owner if the 12 s target is still the goal (it is not met by those two phases alone:
  57 s minus about 25 s is still about 32 s).
