# Phase 8 measure (tree `cd7eda1666`, 2026-12-15)

Status: every criterion measured except 13 (`debt-ok`, see the closing report). The medians of criteria 2 and 3 are not met;
the owner accepted both as named debt on 2026-12-15 (answer A to q-nrplt3as56, given in the lead's chat).

The map was recorded by the owner on 2026-12-15 (one whole Node suite run, 501 files, 349 s, no failing repository test
file) and built by the lead with `test-affected.mjs build`. `M` is the copy of `measure-selector.mjs` in the p08 worktree;
the copy in the main checkout reads 0 commits from a head session, because that session cannot stage the main checkout's
addon.

| # | Command or source | Baseline | Result |
|---|---|---|---|
| 1 | `M probe` of `backlog_door_schema.rs` and `land.rs` | 377 and 376, two crates for the second | met: 10 and 12 selected; `cargo test -p` names only `fgos` and only `fgos-supervision` |
| 2, probe | `M probe` of `packages/process/rust/src/lib.rs`, `readsCrate` | 153 | met: 4 (at most 10), listed below |
| 2, median | `M precision --commits 40`, `rust-src` | 381 | **not met**: 378 (at most 250); 379 on the baseline's own 40 commits |
| 3, probe | `M probe` of `src/cli/command-registry.mjs` | 203 | met: 118 (at most 140) |
| 3, median | `M precision --commits 40`, `js-only` | 10 | **not met** on the current window: 381 (at most 30), 7 commits. On the baseline's own 40 commits: 9 |
| 4 | `M recall --commits 60` | 282 of 290 | met: 328 of 345; the 10 new misses are judged below; the recording run had no failure to miss |
| 5 | `test-deps.test.mjs`, `run-tests.test.mjs` | - | met: both green in the land gate of `7e31d09824` (ticket `c-369893-1797328731043`) |
| 6 | grep of the four texts, count of "affected" in the five | 0 of 385 phase files named the selector | met: the whole-suite commands appear only as release step or fallback; all five files name the affected-test command |
| 7 | `.fgos/config.yaml`; phase 3 report; summary line of a run | fixed 6 | met: no `--test-concurrency`; 996 MiB per slot against an 18,860 MiB cap gives 18 (asks at least 10); the owner's run chose 23 and printed the numbers; `parallelChecks` stays false, reason in the phase 3 report |
| 8 | `cargo metadata` count; guard test | 360 | met: 116; guard green; `#[test]` count equal before and after each join; every `--test <name>` in workflows and doc comments is a declared target |
| 9 | `cargo test -p fgos-supervision --test land`, commit `37c15ae501` | 651 s clean run; 249 s same day | met: 63 s, 168 tests before and after |
| 10 | `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` | 2 errors | met: exit 0 |
| 11 | CI runs 49486654358 (`d703a99ece`) and 49495627532 (`cd7eda1666`) | failed at clippy | met: job `cargo (workspace)` green in both |
| 12 | 20 runs of `gateway_control`; `head_request` with an empty state root; `frame` | flaky | met: 20 of 20, pass, pass |
| 14 | same CI job | never ran | met: `cargo test` green on CI (Linux workspace job), on the integrated tree too |

## Why criterion 2's median does not move

Of the 501 test files, 346 load the Node addon and 203 start the `fgos` or `fgctl` binary. The addon links 26 workspace
crates, so almost every Rust source change rebuilds something those files really load. The crate-path picks the plan
removed (153 to 4) were mostly a second reason for files that also had this one, so the total stayed at 375 to 378.

One false reason is left: 363 files list the host binary in the addon directory as a dependency; 170 test files list a
host binary without starting one. Dropping that entry was simulated on a copy of the record:

| Simulated map | `rust-src` median | Recall |
|---|---|---|
| as recorded | 378 | 328 of 345 |
| host binary counted only when started | 375 | 328 of 345 |
| also ignoring the addon for files that start no binary | 220 | 328 of 345 |

The last row reaches the target only by ignoring an artifact those tests do load, so a Rust change could break them
unseen; the recall figure does not show this risk. It is not proposed.

## After the owner's answer A (`7e31d09824`)

A probed staged host is no longer a dependency; a started one, or one passed to a child process, is. Measured on the same
recording with the staged-host probe entries removed, which is the landed rule; no new recording was made with the new recorder:

| Change | Before the plan | Recorded map | With the landed rule |
|---|---|---|---|
| `packages/supervision/rust/src/land.rs` | - | 374 | 216 |
| `packages/questions/rust/src/lib.rs` | - | 374 | 216 |
| `packages/process/rust/src/lib.rs` | 377 | 375 | 372 |
| median, `rust-src` | 381 | 378 | 375 |
| recall, 60 commits | 282 of 290 | 328 of 345 | 328 of 345 |

The live map in the main checkout is still the one of 2026-12-10. Until `test-affected.mjs refresh` runs there, real
selections keep the old map's extra picks.

## Why criterion 3's median differs

Five of the seven `js-only` commits in the current window select 381 to 386 files and 20 crates, the same signature the
baseline report explains: a contract JSON under `packages/<pkg>/contracts/` counts as a Rust change. The plan lists that
case under Non-goals. The other two select 6 and 73.

## Files selected for reading a crate path (criterion 2)

`test/event-store/door.test.mjs`, `test/scripts/doc-health.test.mjs`, `test/scripts/run-test-canary.test.mjs`,
`test/scripts/run-tests.test.mjs`.

## New recall misses (criterion 4)

The other seven misses are in the baseline list.

| Commit | Missed | Judgment |
|---|---|---|
| `208ed15163` | crate fgos-session-host | a clippy fix inside `tests/release.rs`; nothing else of that crate changed |
| `6be5c6f9e6` | `agents-doctrine-anchors`, `fgos-supervisor-idle-lead` | wording assertions on skill and instruction text; the commit's other paths are the convention crate and a census, which they do not read |
| `6812f485c3` | seven runner and e2e test files | a land that only rewrote tests; the other paths are plans, the suite baseline and helpers of other test files |

In a real run a changed test file is always selected; the measure hides it on purpose.

## Closing gate, first run (`c-141017-1797322666520`, 28 min, red)

The worktree tip was main's own tip, so the gate ran the whole suite, not the plan's diff.

- Node: 4 files red at first. Rerun alone, only `committed-config-render.test.mjs` stayed red: trunk red, row
  `p-ul4fzg7m7f`.
- Rust: stopped while linking the `fgos` crate after 106 s, so no Rust test ran. The log ends in the middle of a line,
  the run's metrics line has no commit, and the authority check after it also exited 101. This fits a full disk; the log
  names no cause.

## Closing gate, second run (`c-358514-1797326614645`, 66 min, tip `cd7eda1666`)

- Rust: exit 0, the whole workspace. Authority check: exit 0, 0 new violations.
- Node: exit 1. Six files red at first, two after the rerun:
  - `committed-config-render.test.mjs`: trunk red, row `p-ul4fzg7m7f`.
  - `self-improve-loop.test.mjs`: "Rust host timed out after 5000ms". It passed in the first gate run on the same tip and on
    CI at `7e31d09824`. Same symptom as row `p-o75wztejlh` (timeout under load).
- The gate did not run on `7e31d09824`, the last land. CI did (run 49514441487): `cargo (workspace)` green and all five
  Node shards green except `committed-config-render`.

No red is new from this plan.

## CI reds outside this plan

Run 49495627532 is red in the same five jobs as the two runs before it. Rows: config doc line `p-ul4fzg7m7f`, Windows
compile `p-c7joj4gc6v`, Windows consumer proof `p-n7d7akmonw`, macOS `p-6vo5qjaaks`.
