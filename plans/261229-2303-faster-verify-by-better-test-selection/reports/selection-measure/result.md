# Selection measurement: new (p08, 5e6af88609) against the released `fgos coding test`

Measured 2026-12-30 23:20 to 2026-12-31 02:45 (Asia/Saigon) on the development machine (24 cores), one timed run at a
time. A red team read the p08 worktree and the fleet's keeper and scheduler ran meanwhile.

## Verdict: GATE FAIL

The new selection is slower for a full run and far slower for typical changes. It recorded no input list, so it selects
every test for every change, and on this repository its runs end red for a reason of its own. Do not land tonight.

## Measured runs (wall time)

| Run | Old | New | New against old | Exit old / new |
|---|---|---|---|---|
| Full (`--base HEAD`) | 1,919 s | 3,208 s | +1,289 s, 1.67x | 101 / 101 |
| Docs-only change | 210 s | 3,174 s | +2,964 s, 15x | 1 / 1 |
| One Node script and its test | 63 s | 3,120 s | +3,057 s, 49x | 0 / 101 |

| Parts (s) | Old full | New full | New docs | New node |
|---|---|---|---|---|
| Node | 207 | 250 | 213 | 207 |
| Cargo, first pass (build included) | 1,606 | 2,680 | 2,589 | 2,607 |
| Cargo, second run of red targets | 106 | 238 | 325 | 266 |
| Tests run | 9,357 | 9,332 | 9,333 | 9,332 |

Docs exit 1 is `doc-health.test.mjs`, red on both sides and probably caused by the synthetic backlog note. The same note
turned `render_roundtrip::every_backlog_file_parses_renders_and_diffs_empty` red on the new side; old ran no Rust.

## Step 1: what the full recording run kept

**Nothing.** Node files with a complete list: 0 of 176. Rust test binaries: 0 of 233 (`inputs recorded for 0 of 233`),
so 0 units. The store still holds its one earlier run (31 units, 18:06) after three full-size new runs. Node time 250 s,
Rust 2,680 s plus 238 s.

## Step 2: what each change selects

`plan --base HEAD` on a detached worktree at 5e6af88609 with a synthetic edit of the files a recent main commit touched.
Each plan took under 1 s on both sides. New selected **57 of 57 Rust units and 176 of 176 Node files in all ten cases,
none deferred**, every one with the reason "no complete list ... is kept".

The old column below is measured only for docs and node. The others are **estimates**: Node is the median of past
released runs with a similar file count (spread is wide, 32 to 674 s), Rust is the sum of the plain per-binary times of
`reports/tracing/result.md`, compile time not included.

| Change | Old selects (Node files run / Rust crates) | Old time | New time |
|---|---|---|---|
| docs only | 11 / 0 | 210 s measured | 3,174 s measured |
| one Node script and test | 21 / 0 | 63 s measured | 3,120 s measured |
| one `apps/fgos` test file | 16 / 1 | ~890 s est. | ~3,100-3,200 s |
| leaf crate (`observe`) | 95 / 9 | ~870 s est. | same |
| core crate (`process`) | 96 / 41 | ~1,800 s est. | same |
| execution engine, two files | 61 / 2 | ~820 s est. | same |
| apps plus host-runtime contract | 99 / 35 | ~1,790 s est. | same |
| `Cargo.lock` package version | 96 / all | ~1,900 s est. | same |
| `core/config-standard` yaml | 13 / 0 | ~100-360 s est. | same |
| coding pack source | 24 / 1 | ~340 s est. | same |

The new times of the eight estimated rows rest on the three new full-size runs, which all select what these plans select.

For scale: of 2,145 first-parent commits on main in the last 12 days, 1,557 touch only docs or plans.

## Causes

1. **Libtest output is paired wrongly, so nothing is kept.** `adapters/rust/libtest.rs` pairs the Nth `test result:`
   block of stdout with the Nth binary cargo announced. Tests that start their own test binary print extra summaries
   (first pass of the full run: 298 summaries for 288 announced binaries; 7 under `fgos-git`'s `all` alone). The pairing
   shifts, about 30 binaries read "printed no summary" or "do not add up", and the run ends with
   `two results name one test: rust fgos-human-gate::cross_store  refs_remote::queued_worktree_add_child`.
   - `test/run.rs` calls `keep` only when `by.is_some()`, so that one duplicate drops the lists of Rust **and** Node.
   - A nameless failure also marks every Rust record incomplete (`adapters/rust/run.rs`, `nameless`).
   - All three new full runs ended this way. It does not heal: any run that includes these tests records nothing.
2. **The same fault makes the run red by itself.** A duplicate identity or a "proves nothing" suite sets a non-zero
   status, and these are unnamed reds. By the plan's rule an unnamed red counts against the branch. I did not run
   `fgos coding verify`, so its verdict on this is read from code and plan, not measured.
3. **Every binary is traced.** Cargo's first pass went from 1,606 s to 2,589-2,680 s (+61 to +67%). Phase 3 measured
   +57% on plain per-binary sums. `verify.tests.rust.untraced` is not configured, and this land changes no config.
4. **More reds to run again.** 5 to 8 targets against 1. Most pass the second, untraced run (flaky), which costs 238 to
   325 s against 106 s.
5. **Deferral is lost.** Old left 13 to 23 heavy Node files to the full run; new defers none when no list exists.
   Node's full time itself is not slower (207-250 s against 207 s).

## Reds that stay after the second run

- `head_relay::the_keeper_records_that_a_row_the_owner_wants_discussed_needs_a_shaper_and_no_discovery`: red with old too.
- `rust_adapter::result_store_the_trace_runner_hashes_a_binary_once_a_run`: red in all three new runs, not in the old
  full run. Cause not examined.

## Options

A. **Do not land tonight (recommended).** Fix cause 1, then measure again. Speed with working lists has never been
   measured, so a fix alone does not pass the gate.
B. Fix cause 1 by taking each binary's stdout on its own (the target runner `strace-runner.sh` already wraps every
   binary) and make `keep` drop only what is ambiguous, not the whole run. No config change.
C. Switch to `results: junit` with nextest (installed here, not on fg-server). It avoids text pairing, needs a config
   change the plan excludes from this land, and old and new releases share that config.
D. For tracing cost: list the slow binaries as untraced (config change; each then runs on every change, `fgos::test::all`
   alone is 688 s), or trace less often. To decide after B, from a new measurement.

## Notes

- Both sides printed or met `the result store was not read: no such table: surroundings` (new side only): the store on
  disk predates that table. From the code, a first successful write creates it. It does not change the result here.
- Six lines of my runs were added to the main checkout's `.fgos/runtime/test-affected-runs.jsonl`; leave them out of
  plan statistics (`base: HEAD`, 2026-12-30T17:18Z to 19:43Z).
- Raw logs, plan JSON and scripts: `/home/vantt/projects/forgent/.fgos/runtime/tmp/selmeasure/`.
- The scratch worktree was removed. The p08 worktree is clean. Build output went only to
  `/home/vantt/.cache/fgos-owner-p07`. Disk stayed at 38 GB or more on `/` and 30 GB or more on `/data`.

## Re-measure after the fixes (p08 7b194d9929, 2026-12-31 05:43-05:46, plan only, no suite run)

**New finding:** Rust lists hold only in a worktree with the same `.cargo/config.toml`. `fgos` worktrees each get their
own `target-dir` line there, and all 120 complete binary lists name the file. In a worktree without p08's line, new
selects **57 of 57 crates for all ten changes**. Copying the line in gives the figures below (the best case).

Seconds, **estimates** except old docs/node. Rust = traced per-binary times (phase 3) scaled to 2,460 s for everything,
against 1,606 s plain; second runs of reds left out. Node new: 207 s scaled by file weight, about 210 s in every row.

| Change | Old picks: Node / crates | Old | New picks: Node / crates | New now | With (1) | With (1)+(2) |
|---|---|---|---|---|---|---|
| docs | 11 / 0 | 210 (measured) | 131 / 33 | 2,580 | 1,740 | 1,370 (1,030) |
| Node script+test | 21 / 0 | 63 (measured) | 134 / 32 | 2,580 | 1,740 | 1,370 (1,030) |
| apps test | 16 / 1 | 830 | 132 / 33 | 2,590 | 2,010 | 1,640 (1,300) |
| leaf crate | 95 / 9 | 810 | 131 / 37 | 2,590 | 2,040 | 1,690 (1,370) |
| core crate | 96 / 41 | 1,650 | 131 / 45 | 2,600 | 2,600 | 2,590 (2,580) |
| engine | 61 / 2 | 760 | 131 / 33 | 2,590 | 2,030 | 1,670 (1,340) |
| apps+contract | 99 / 35 | 1,650 | 134 / 43 | 2,600 | 2,590 | 2,560 (2,530) |
| Cargo.lock | 96 / 57 | 1,750 | 131 / 57 | 2,670 | 2,670 | 2,670 (2,670) |
| config yaml | 13 / 0 | 100-360 | 131 / 38 | 2,580 | 1,740 | 1,600 (1,470) |
| coding pack | 24 / 1 | 330 | 134 / 35 | 2,580 | 1,740 | 1,370 (1,040) |

- Without the p08 line, "New now" is about 2,670 in every row. New defers no Node file; many still have no list.
- (1): a binary with no list runs plain unless its crate is rebuilt. It saves time but leaves nothing out.
- (2): **rough**. Which 59 binaries gain a list is not known, so I took 59/112 of the time of crates picked only for
  want of a list. In brackets: all 112 gain one. The 112 hold 1,611 of 1,757 plain seconds (`fgos` alone 688).
- **Verdict: GATE FAIL.** New is slower than old in all ten rows now and in both what-if columns.
