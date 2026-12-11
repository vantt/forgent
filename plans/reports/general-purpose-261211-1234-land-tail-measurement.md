# Land tail measurement (c-24932: ~689 s after the slot release)

Date 2026-12-11, code at main f3686f96db. Machine: fg-server (the same host as the ticket), 24 cores, 30 GB RAM, ext4/NVMe.
Method: measurement-only tests that call the real functions (never landed), plus read-only reads of the real Git journal.

- `packages/git/rust/tests/measure_land_tail.rs` (journal scan, retained listing, free pass on a throwaway repo)
- `packages/distribution/rust/tests/measure_land_tail_targets.rs` (trim of a synthetic cargo target, /proc probe)
- Run with `cargo test --release ... -- --ignored --nocapture`; env: `FGOS_MEASURE_MAIN`, `FGOS_MEASURE_STATE`, `FGOS_MEASURE_DIR`, `FGOS_MEASURE_SCALE`, `FGOS_MEASURE_MODE`.

## 1. Steps after the merge, in order (paths land), main

| # | Step | Source |
|---|------|--------|
| 1 | push done, `paths_commit` returns, `land_paths` sets `slot_held_ms` and drops the merge slot | packages/supervision/rust/src/land.rs:3436 (return of land_paths 3413) |
| 2 | `free_retained_candidates` (runs after every settled land) | land.rs:676 -> 704 |
| 2a | `free_retained_land_chains` -> `free_retained_land` -> `list_retained_land`: `Wal::scan(1_000_000)` verifies every ledger entry (176k), then per entry `compacted()` again, per retained chain `inspect`, pin listing | packages/git/rust/src/incidents.rs:1017, 935; recovery.rs:136; wal.rs:3696, 3153 |
| 2b | per retained candidate with a worktree or of own writer: `release_dead_writer_land` / `acknowledge_land` -> `remove_land_candidate` (git status, worktree remove) or `reclaim_refused_land_candidate` (git status, per-dirt compare) | packages/git/rust/src/land.rs:3077, 3129; worktree.rs:1181, 1364 |
| 2c | `free_dead_gate_candidates` (dir listing, process-fact judge) | packages/git/rust/src/land.rs:1150 |
| 2d | `free_orphaned_candidate_targets` (`remove_dir_all` of candidate cargo targets whose checkout is gone) | land.rs:825 |
| 3 | settle pending widens (`store.clear`) | apps/fgos/src/wiring/supervision.rs:4440 |
| 4 | `trim_land_target`: config reads, `hold_land_slot` (trunk resolve + slot, wait 0), `disk_space`, `trim_shared_to_budget_and_floor` over land+release+seat+heads: `size_of` walk, `in_use_by_process` (/proc fd scan), per removed entry `size_of` + `remove_entry` | supervision.rs:4459; worktree.rs:337, 293, 282; targets.rs:292, 363, 435, 337, 350 |
| 5 | result JSON, `record_land_attempt` (one metrics append) | supervision.rs:4526, 5505 |

The second trim copy (worktree-removal port) is not on a paths-land path: `clean_landed_worktree` runs only for branch lands.

## 2. Measurements (seconds)

Idle = load average < 2, warm cache. "Flood" = my own load generator, at most 8 workers (6 buffered 3 GB writers + 2 fsync small-file writers), PSI io "some" 40-75 %.

| Step | Idle warm | Idle, data cache evicted | Under load |
|------|-----------|--------------------------|------------|
| 2a `Wal::scan` on the REAL journal (176,6xx ledger entries, 1,889 retained dirs) | 1.78 | 30.2 | 147.8 (flood, cache cold); 1.86 (flood, cache warm) |
| 2a `list_retained_land` (real, 70 candidates) | 3.5 | n/a (scan inside it is cold: 30 s + 3.5) | 3.6-3.7 when warm |
| `fgos git status` (same scan family, real) | 9.2 | | 18.3 (8-worker mixed load) |
| 2b free pass, 4 candidates of a 15k-file repo (3 freed, 1 dirty kept, same note as the anchor) | 3.5 | | 4.5 / 17.1 (fsync load; 146 fsync, 103 bwrap+git children) |
| 2b real `git status` of the 4 real retained candidates | 0.05-0.10 each | | |
| 2c `free_dead_gate_candidates` | ~0.00005 | | |
| 4 `in_use_by_process` (592 real processes) | 0.007-0.010 per call, 3 calls | cold 0.031 | 0.011 / 0.110 (flood) |
| 4 `size_of` walk, synthetic target 250k entries / 13 GB | 0.24 | | 0.26 (fsync load, warm) |
| 4 whole trim (walk + 370 MB removal, 3,899 entries), x1 (50k entries / 2.7 GB) | 0.075 | | |
| 4 whole trim, x5 (250k entries / 13 GB) | 0.30-1.0 | | 0.32-1.2 (fsync load, warm) |
| 4 whole trim, x3 (150k entries / 8 GB) | | 2.6 (cache evicted, disk settling) | 62.8 (flood) |

Real objects, read-only: land cargo target now has 8,665 files / 461 dirs (walk 0.011 s); journal 176,6xx compacted + 1,889 operation dirs, 749 MB.
Ledger size at the anchor: 173,452 entries (vs 166,395 on 12-09 04:26), so it did not grow meaningfully between fast and slow lands.

## 3. Real-ticket evidence

- Of the 80 land tickets, the 12-09/12-10 ones with `slotHeldMs` have tails: 3.6-3.8 s (12-09 04:26, after a 10-day gap), 14.7, 14.2, 17.0, **64.5 s** (12-10 10:16, 26 h after the previous land), 689 s (anchor). Within-budget lands never exceeded 64.5 s.
- WAL records of the anchor's process: the last Git journal write is at 13:03:34.19 (op `-4`), exactly at the slot release (13:02:56.2 + 37.9 s). Nothing from this process is written to the journal in the next 689 s. So the tail contains no journal write step (no acknowledge, no compaction, no worktree removal chain). It is reads, listing, and the trim's removals.
- The four trim directories' last removal at 13:15:03.306-.313 and the result stamped 13:15:03.319: the trim was the last act, finished 6 ms before the result.

## 4. Verdict

- No step reproduces ~689 s on an idle or lightly loaded machine. Every post-merge step is seconds or less warm: sum about 5-8 s (list 3.5 + free pass ~1-3 + trim <1). **Measured.**
- No CPU-bound step can account for it (the machine had 24 cores, the steps run at 1-100 % of one core; `fgos git status` at 1 % CPU for 7 min says the same). **Derived.**
- Pure CPU load (4 spinners) alone did not stretch any step. **Measured.**
- Steps that CAN reach minutes are the ones that read or delete many small files with a cold cache on a busy disk:
  - journal scan inside `list_retained_land` (every land runs it): 148 s measured under a write flood, 30 s with only the data cache evicted;
  - trim size walk + removal on a 150k-entry target: 63 s measured under the flood vs 2.6 s idle (24x); the anchor trimmed a 4.9 GB target, entry count unknown;
  - `free_orphaned_candidate_targets` (`remove_dir_all` of GB-scale candidate targets): not measured, same mechanism, estimate only;
  - free pass fsync cost: 4 candidates, 146 fsyncs (avg 58 ms, max 0.96 s under load).
- Steps that cannot: `in_use_by_process` (max 0.11 s), `free_dead_gate_candidates`, config reads, metrics append, `hold_land_slot`.
- Most probable (not proven) explanation: the tail is disk contention multiplying the metadata-heavy reads (journal scan + trim walk/removal, possibly both, plus candidate-target removal) on a cold cache. My strongest single reproduction is 148 s scan + 63 s trim under an artificial flood, that is about 3.5 min, 30 % of 689 s. Reaching 689 s needs about 3x worse contention than my flood, which is plausible for the real machine (load average ~10, many cargo builds) but **not reproduced**. Confidence: high that no single step is slow by itself; medium that I/O contention on the journal scan and trim is the cause; low on which of the two dominated.
- Why only c-24932 is "trimmed" and slow: a trim runs only when the target is over budget; the within-budget lands skip the removal, the in-use probe and the per-entry sizing, but they still pay the journal scan. The 64.5 s tail after a 26 h gap on a within-budget land fits the cold scan (30 s measured with data cache evicted).

## 5. What cannot be measured faithfully and the smallest safe instrumentation

- Cold dentry/inode cache and the real disk contention of 13:03-13:15 (no root to drop caches, no `sar`/atop history on the machine).
- The number of filesystem entries of the land target at 13:03 and any orphan candidate target removed in step 2d.
- Smallest real instrumentation: in `run_land` (supervision.rs) wrap three calls with `Instant` and add to the ticket result `data.tailMs = {freeRetained, trim, ...}`: `free_retained_candidates` (land.rs:676), inside it `list_retained_land` and `free_orphaned_candidate_targets` separately, and `trim_land_target` (worktree.rs:337: `size_of` entries counted, removed entries, ms of walk vs removal). The `Trim::Trimmed` struct has `before/after/removed`; add `entriesWalked` and `walkMs/removeMs`. No other change is needed; `record_land_attempt` already stores total duration.

## Open questions

1. Is the journal scan (176k entries, one directory) worth bounding (archive via the existing `archive_old_ledger`) regardless of the trim, since every land pays it?
2. Was another heavy writer (a release check, cargo gates of other heads) active 13:03-13:15? Only the supervisor's events could tell.
3. My reads touch the real journal (read-only; relatime kept atimes unchanged for 98 % of sampled entries).
