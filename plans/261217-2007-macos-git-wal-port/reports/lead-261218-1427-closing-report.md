# Closing report — the Git WAL opens, records and recovers on macOS

**Outcome:** the journal runs on macOS with the same refusals as on Linux, proved on a macOS runner; Linux and Windows
are unchanged. Criteria 1 to 5 are met. Criterion 6 is met in its allowed form: `fgos-git` stays out of the macOS leg
of `ci.yml`, and the comment names the one remaining cause and its row.

Plan branch `macos-git-wal-port/plan`: `d15cbbd830` (phase 1: journal port, workflow, spec, changelog, census),
`0eebfb8159` (phase 2: `ci.yml` comment and the packaging spec), and two syncs with main (`6e17817254`, `b738564fd2`,
which carries the regenerated census). Phase 1 detail: `lead-261218-1248-phase-1-port-verified.md`.

## Evidence by criterion

| # | Criterion | Evidence |
|---|---|---|
| 1 | journal unit tests pass on `macos-latest`, none ignored | run 50235629051 on `d15cbbd830`, step `WAL unit tests`: `35 passed; 0 failed; 0 ignored` (311 s) |
| 2 | no Git door answers `git-wal-unsupported` on macOS | same run, step `No Git door refuses the WAL` succeeded; the text appears in the log only as the step's own script |
| 3 | durability order holds; spec names `F_FULLFSYNC` | same run: `durable_directories_are_synced_once_per_process_and_records_keep_their_syncs` and `begin_replay_syncs_both_directories_after_creator_stopped_before_parent_fsync` ok; `docs/platform/git/spec.md` §5 "macOS: the Git journal" names `F_FULLFSYNC` via `File::sync_all`, Rust 1.99.0 `library/std/src/sys/fs/unix.rs` |
| 4 | a child of a moved-and-replaced directory is refused, not `NotFound` | same run: `a_child_opened_through_a_directory_that_was_moved_and_replaced_is_refused` ok (both cases) |
| 5 | Linux and Windows unchanged | Linux: all 34 `wal::tests` pass (the 10k scale test alone, 1726 s); the closing gate's affected Rust and Node tests are green. Windows: `cargo check --locked -p fgos-git --all-targets --target x86_64-pc-windows-msvc` passes. The wal.rs diff only moves the `path` field's cfg from `windows` to `not(linux)` and adds macOS-only code (review confirmed) |
| 6 | [debt-ok] macOS leg no longer leaves out `fgos-git`, or the comment names each cause and row | allowed form: the crate stays out; `ci.yml` and the packaging spec now say the journal runs on macOS and name the cause below with row p-ciwn2xwl4i |

The macOS run is on `d15cbbd830`. `wal.rs` and `packages/durable-file/**` did not change after it (the later commits
touch only `ci.yml`, the packaging spec and the census), so the run proves the landed `wal.rs`.

## The other `fgos-git` failures on macOS, by cause

All 41 failing tests of the full `fgos-git` run (step 2) have one cause: the holder-lock borrow has no lock driver on
macOS. 24 refuse directly with `borrow-unsupported` or `publication-borrow-unavailable`. The other 17 are downstream:
`apply_restore` and the config edits borrow the checkout scope (`checkout::scope`) before they write any journal intent,
so a later journal read finds nothing (`NotFound` at `native_lock.rs:664` and `repository_config.rs:280`), assertions
that expected a different refusal fail, and child-process fixtures exit early, after which the parent finds no repo
(`git-driver-io: No such file or directory` at `safe_restore.rs:199`). Row **p-ciwn2xwl4i** (macOS lock driver,
lock-holder listing and atomic exchange) owns that cause; no new row was needed.

## Closing gate and verification

- `fgos release check --worktree` on `6e17817254`: green (Node 936/937 pass, 1 skipped; affected Rust tests; authority
  0 new violations; `cargo fmt --check`). Rerun on the final tip `b738564fd2` after the second sync (ticket
  c-50111-1797578803500): Rust tests, authority and fmt green; Node red on one test only,
  `test/scripts/check-decision-citation-drift.test.mjs` "CLI run against the real repo root ... exits 0", which is the
  trunk-red citation drift below.
- `node scripts/check-decision-citation-drift.mjs`: no new findings on `6e17817254`. After the second sync it shows 15
  findings in `plans/backlog/p-jctgbaw444-*.md` and `plans/backlog/p-mi3rofswm7-*.md`. Main `292d7664f4` shows the same
  15 and the branch does not touch those files, so they are trunk red, handed to the supervisor (coordination-help
  `5ae336d5badcac77`).
- `test/repo/ci-workflow-advisory-legs.test.mjs` passed inside the gate's Node run.

## What went wrong, and what it cost

- Three `code:implement` units timed out while compiling and testing under a load of 11 to 17. The lead ran the
  verification outside the sandbox and used an edit-free unit to commit.
- The confined regenerate chain renders `AGENTS.md` without its "Outside tools" section, because the sandbox cannot see
  the outside-tool texts, and leaves it dirty in the worktree. `fgos coding verify` then refuses `verify-tree-dirty`.
  This is recorded as friction `confined-regenerate-drops-outside-tools-section`, and coordination-help
  `96c46c207fe45697` asks the supervisor to restore the file. The checks `coding verify` would have run were run one
  by one on the committed tip instead.
- The first land was refused `land-conflict-aborted` on the census, because main moved during the 56-minute gate. A
  sync unit regenerated it.

## Land

`fgos land macos-git-wal-port/plan` on the verified tip `b738564fd2` was refused `main-checkout-dirty-overlap`
(ticket c-53678-1797582594295): `.fgos/config.yaml` is dirty in the main checkout from an edit that is not this plan's.
The supervisor filed it as owner question q-rlzakpdcop. Phase 2 is parked on that question. Once it is answered and
the main checkout is clean, the lead lands the same branch. If main has moved by then and the land is refused again,
the lead refreshes the branch and re-verifies first.

## Cleanup

The plan worktree `/home/vantt/projects/forgent-worktrees/261217-2007-macos-git-wal-port-plan` holds the uncommitted
`AGENTS.md` render, which must never be committed, so the land keeps that worktree. It goes to the supervisor by name.

### Update 2026-12-18 23:04 (lead)

The owner answered q-a24aqwnbg7 and merged main into the plan branch locally (`b564a448e7`, not pushed; census check
passes, `wal.rs` unchanged). Main then moved again: `fgos land macos-git-wal-port/plan` (ticket c-1507-1797609673467)
refused `land-conflict-aborted` on `docs/platform/git/spec.md` and the census. The lead cannot refresh: the plan
worktree's git directory is read-only to the lead, `fgos run --sync` is refused `lead-run-outside-case`, and
`fgos workflow propose` answers `host-output-unreadable` with its JSON cut at about 2280 bytes before the refusals
(friction `workflow-propose-output-truncated`). The spec conflict needs both sides kept: main's changes and §5
"macOS: the Git journal". Phase 2 is parked again; supervisor event raised.

### Landed 2026-12-18 23:36 (lead)

The owner finished the refresh by hand: `f55a8ac215` (main at `49342c5ef3`, spec kept both sides) and `9cd55c8a97`
(main at `a2d607d153`, census regenerated, `git-one-door-scan --check` 0 undeclared). The branch differed from main only
in this plan's footprint. `fgos land macos-git-wal-port/plan` (ticket c-26996-1797611747279) landed it as
`d4435ad19d` with all seven footprint files, no retries. `wal.rs` did not change after macOS run 50235629051, so that
run still proves criteria 1 to 4. Phase 2 and the plan are `done`.

Cleanup: the land kept the worktree `/home/vantt/projects/forgent-worktrees/261217-2007-macos-git-wal-port-plan`
(`worktree-live-cwd-preserved`) and the branch (`branch-in-use`); both are delivered and go to the supervisor for
`fgos worktree remove --delivered-to main`.
