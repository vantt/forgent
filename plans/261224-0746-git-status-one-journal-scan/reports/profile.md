# Where the time of `fgos git status` goes

## Final figures, 2027-01-02 (the code that lands)

A status on the main checkout went from a median of 14.7 s to a median of 4.0 s, in debug builds. It opens every journal
file once. The sections after this one are the first profile, of 2026-12-25, kept as they were written.

**How it was measured.** Before is main at `0b3381e332`; after is `fa42763252`, the same main with this change merged in.
Both are debug builds (`dev` profile) of one small program, kept out of the repository, that calls `read_git_status` on
the main checkout with a temporary state root and prints wall time, its own CPU time and the CPU time of the Git commands
it started. Machine: fg-server, 24 CPUs. The repository had about 2,930 finished chains, 56,536 ledger entries and 23 linked
worktrees. The order alternates, so that neither side always runs on the cache the other one left.

| time | code | wall s | own CPU s | Git CPU s | load | `some avg60` |
|---|---|---|---|---|---|---|
| 17:22:28 | before | 16.047 | 12.765 | 4.799 | 5.36 | 8.85 |
| 17:22:44 | after | 4.123 | 3.498 | 2.982 | 5.14 | 7.08 |
| 17:22:48 | after | 3.968 | 3.449 | 3.054 | 4.81 | 6.65 |
| 17:22:52 | before | 14.708 | 12.522 | 4.375 | 4.67 | 6.22 |
| 17:23:07 | before | 14.779 | 12.552 | 4.502 | 3.93 | 6.53 |
| 17:23:22 | after | 3.951 | 3.401 | 3.258 | 3.28 | 5.17 |
| 17:23:26 | after | 4.012 | 3.403 | 3.967 | 3.10 | 4.87 |
| 17:23:30 | before | 14.555 | 12.680 | 3.115 | 3.10 | 4.56 |
| 17:23:44 | before | 14.574 | 12.603 | 4.139 | 2.93 | 3.54 |
| 17:23:59 | after | 3.802 | 3.364 | 3.252 | 2.50 | 2.81 |

Four more runs started right after two builds had written to the disk. The change saves CPU and repeated reads; it does
not remove the wait for a busy disk, and one run after the change passed 10 s:

| time | code | wall s | own CPU s | Git CPU s | `some avg60` |
|---|---|---|---|---|---|
| 17:24:43 | before | 22.274 | 12.723 | 3.886 | 1.90 |
| 17:25:05 | after | 12.558 | 3.481 | 3.495 | 12.65 |
| 17:25:18 | after | 8.209 | 3.445 | 3.846 | 16.53 |
| 17:25:26 | before | 14.648 | 12.565 | 2.858 | 18.77 |

**Per part**, wall ms, with timers added to copies of both versions (first and second run of each; order before, after,
after, before; `some avg60` 4.1 to 5.5). In each scan the finished chains took 368 to 384 ms and the ledger 2,554 to 2,683 ms.

| part | before, 1st | before, 2nd | after, 1st | after, 2nd |
|---|---|---|---|---|
| journal facts (before), the one reading (after) | 3090 | 3127 | 2927 | 3015 |
| journal summary | in the line above | in the line above | 60 | 67 |
| pending list | 3018 | 3053 | 0 | 1 |
| retained Land list | 5906 | 5913 | 12 | 12 |
| worktree check | 2630 | 2790 | 640 | 1804 |
| the rest (total minus the parts) | 77 | 50 | 48 | 47 |
| total | 14721 | 14933 | 3687 | 4946 |

**Opens of journal files**, `strace -f -y -qq -e trace=openat`, successful opens only, one traced run each:

| | before | after |
|---|---|---|
| ledger entries | 56,575 | 56,576 |
| opens of them | 226,300 (4 for each) | 56,576 (1 for each) |
| finished and open chains, records in them | 2,911 and 6,673 | 2,911 and 6,673 |
| opens of records | 33,244 (5 for most, 6 for the listed chains) | 6,673 (1 for each) |

When an interrupted compaction left the operation directory of a compacted chain, its ledger entry is also opened once.
No such directory was in the traced runs, so that case is measured on the fixture of the test
`archiving_leaves_an_entry_whose_operation_directory_still_exists_and_restore_never_hides_a_live_chain`: an independent
reviewer traced 1 open in a status reading and 2 in a plain scan.

**Same report.** The reports of the last run before and the last run after are equal in every part except the journal part, where the
later one counts three more finished chains and one more ledger entry: the journal is live.

**Limits.**

- These are debug builds. Unoptimized code overstates CPU work, so the factor in a release will be smaller. The installed
  release without this change answered in 6.4 s and 5.3 s on this machine the same day at 15:51, host included.
- No release with this change has been measured, and nothing was measured on fg-server2. Criterion 5 covers both.
- No run started on an empty page cache.

## Conditions of the first profile, 2026-12-25

- Machine: fg-server (24 CPUs). Builds: **debug** builds of `read_git_status`, run on the main checkout with a temporary
  state root through a temporary example program with timers (both removed since). Times are not those of a release.
- Date: 2026-12-25. Times are wall ms / CPU ms. CPU time above wall time means more than one thread or process ran.
- Disk pressure: `some avg60` of `/proc/pressure/io`. A run with a value over 20 is marked **P** (taken under pressure).
  A range is the lowest and highest value printed during the run.
- Load average (1, 5, 15 min) was recorded at these points; for the other runs it was not recorded:

  | when | load average |
  |---|---|
  | 14:34:13, just after the second run | 9.74, 25.64, 34.73 |
  | 14:34:53, start of `before-3` | 7.86, 23.14, 33.51 |
  | 14:47:02, start of `after-1` | 25.29, 26.59, 30.72 |
  | 14:48:21, start of `after-3` | 22.19, 24.88, 29.75 |
  | 14:49:29, start of `after-7` | 15.64, 22.67, 28.67 |
- Each run saw 49 linked worktrees checked and reported 49 worktree issues. "Chains" is the number of finished chains
  still on disk (`retainedChains`).
- Code states: **old** is the code before the change; **shared** reads the journal once but still checks worktrees one
  at a time; **final** also checks up to 4 worktrees at a time.
- "Finished chains" is the scan of the operation directories, "journal ledger" the scan of the compaction ledger. In the
  old code each journal part runs both scans again. "The rest" is the total minus the parts.

## Old code

The first two runs have no log file left; the figures here are the ones kept from their output. In the first scan of the
first run the finished chains took 99 ms and the ledger 38921 ms; in the second run, 103 ms and 1131 ms.

| run | chain dirs | finished chains | ledger entries | journal facts | pending | retained Land | worktrees | rest | total wall | `some avg60` |
|---|---|---|---|---|---|---|---|---|---|---|
| first, cold **P** | 357 | 351 | 23171 | 39066 / 3320 | 1312 / 1250 | 2423 / 2420 | 26190 / 11320 | 320 | 69311 | 30.6 to 33.2 |
| second, right after **P** | 360 | 354 | 23176 | 1264 / 1260 | 1243 / 1250 | 2436 / 2430 | 9024 / 12310 | 76 | 14043 | 26.1 to 29.0 |

| run | chains | ledger entries | journal facts (finished chains + ledger wall) | pending | retained Land | worktrees | rest | total wall | `some avg60` |
|---|---|---|---|---|---|---|---|---|---|
| later run `before-3` | 367 | 23179 | 1271 / 1270 (105 + 1135) | 1262 / 1260 | 2429 / 2430 | 8326 / 7680 | 126 | 13414 | 19.7 to 20.0 |
| run right after, `before-4` **P** | 369 | 23181 | 1264 / 1270 (106 + 1129) | 1256 / 1250 | 2427 / 2430 | 7294 / 8370 | 57 | 12298 | 20.0 to 20.7 |

## Shared reading only (worktree check still sequential)

"Journal" is the one shared reading (finished chains and ledger together). The pending and retained Land parts now only
use it. All CPU figures for the pending part are 0.

| run | chains | ledger entries | journal read (chains + ledger wall) | journal summary | pending | retained Land | worktrees | rest | total wall | `some avg60` |
|---|---|---|---|---|---|---|---|---|---|---|
| `after-1` **P** | 362 | 23218 | 1289 / 1270 (122 + 1166) | 35 / 40 | 0 | 6 / 10 | 28085 / 9500 | 121 | 29536 | 28.2 to 28.9 |
| `after-2` **P** | 362 | 23223 | 1226 / 1220 (100 + 1125) | 25 / 40 | 0 | 6 / 0 | 10072 / 9930 | 62 | 11391 | 27.2 to 28.1 |
| `after-3` **P** | 362 | 23223 | 1262 / 1260 (104 + 1158) | 25 / 20 | 0 | 5 / 10 | 11387 / 7880 | 125 | 12804 | 23.4 to 23.9 |
| `after-4` **P** | 363 | 23223 | 1260 / 1270 (103 + 1156) | 25 / 30 | 0 | 7 / 0 | 9803 / 9500 | 193 | 11288 | 23.9 to 25.5 |
| `after-5` **P** | 349 | 23228 | 1265 / 1260 (113 + 1151) | 25 / 30 | 0 | 6 / 10 | 7606 / 10740 | 480 | 9382 | 23.8 to 24.7 |
| `after-6` **P** | 349 | 23229 | 1258 / 1270 (117 + 1141) | 25 / 20 | 0 | 6 / 10 | 7883 / 9120 | 465 | 9637 | 23.8 to 24.1 |
| `after-7` | 352 | 23232 | 1302 / 1310 (100 + 1202) | 23 / 20 | 0 | 5 / 10 | 7239 / 7560 | 134 | 8703 | 19.2 to 19.5 |
| `after-8` | 355 | 23232 | 1239 / 1240 (99 + 1139) | 25 / 20 | 0 | 6 / 10 | 8788 / 11320 | 72 | 10130 | 18.8 to 19.2 |

The journal cost fell from about 5.0 s (three parts) to about 1.3 s. The worktree check was then the largest part, and
no run was under 8 s, so the worktree row of the fix table applied.

## Final code (two runs in a row)

| run | chains | ledger entries | journal read (chains + ledger wall) | journal summary | pending | retained Land | worktrees | rest | total wall | `some avg60` |
|---|---|---|---|---|---|---|---|---|---|---|
| first, `final-1` | 358 | 23236 | 1607 / 1570 (158 + 1449) | 42 / 50 | 0 | 10 / 0 | 3917 / 10020 | 95 | 5671 | 10.5 to 10.6 |
| second, `final-2` | 358 | 23236 | 1597 / 1580 (163 + 1433) | 31 / 40 | 0 | 7 / 10 | 5098 / 9650 | 94 | 6827 | 10.4 to 10.5 |

Both runs are under 8 s, so the stop rule is met and no other row of the fix table was applied.

Limits of these figures:

- No cold first run of the final code exists. "First" here means the first of two runs in a row, on a warm cache.
- The calm runs of the final code are not compared with a calm run of the old code: the old code's figures were taken at
  `some avg60` about 20 and above.
- One small edit in `worktree.rs`, asked for by clippy, was made after these two runs. It was not timed again.
- These are debug builds on fg-server. The installed release on fg-server2 was not measured.

## Opens of journal files

`strace -f -y -qq -e trace=openat`, successful opens only, on the main checkout with the two debug binaries, 2026-12-25
at about 15:18. These runs were traced, so their times are not timings.

| | old code | final code |
|---|---|---|
| ledger entries | 23398 | 23394 |
| opens of ledger entries | 93571 | 23394 |
| opens per ledger entry | 4.00 (23385 entries 4 times, 9 three times, 4 once) | 1 (all once) |
| finished-chain directories | 375 | 356 |
| records in them | 1514 | 1438 |
| opens of records | 7338 | 1438 |
| opens per record | 4.85 | 1 (all once) |
| record opens per chain | 19.6 (about 4 records per chain) | 4.04 (the records of one chain) |
| times each chain is opened, by its first record | 334 chains 5 times, 20 chains 6 times (the listed ones), 21 once | every chain once |

The listed chains are no longer opened a second time: the listing uses the chain the scan kept.

The journal is live and chains are compacted while a status runs. That is the likely reason why a few entries of the
old code were opened fewer times than the rest; it is not proven.
