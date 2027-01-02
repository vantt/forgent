# Closing report: `fgos git status` reads the journal once

The change is on main as `ca82c1600c` since 2027-01-02. On the main checkout of fg-server the median of five alternating
runs went from 14.7 s to 4.0 s in debug builds. No release that carries the change has been measured yet.

## Acceptance criteria

| # | result | evidence |
|---|---|---|
| 1 | met | `profile.md`, "Final figures": per part, two runs of each version, CPU apart from wall, counts, `some avg60` |
| 2 | met | `strace` on the main checkout: 56,576 ledger entries and 6,673 chain records, each opened once (before: 4 times, and 5 for most). Leftover directory of an interrupted compaction: 1 open, traced by a reviewer on a test fixture |
| 3 | met | `cargo test -p fgos-git` green, no assertion of `tests/incidents.rs` weakened, new test `a_damaged_ledger_entry_fails_the_worktree_part_only_while_its_operation_directory_exists` |
| 4 | met | `docs/platform/git/spec.md`, "Verified scan and counting scan" and the section 20 entry of 2026-12-25, which carries the figures of the first profile |
| 5 | live proof, open | row `p-ruetyjdhnj`, owner supervisor, due 2027-01-04 18:15 +07; if no release carries the change by then, 24 hours after the one that does |

Pre-land verify: `fgos coding verify --base main` on `e963a7997a`, 6 checks and 7,086 tests, no red.

## Reviews

- Code of the last fix: a red team (Gemini) passed it and re-ran the test binaries. A reviewer (GPT) had one finding, that the
  single open was not measured; accepted, and closed by the red team's trace.
- Speed, asked for by the owner: another model (Gemini) passed the figures, the method and the code. Two minor findings,
  both deferred: a second lookup of a chain's first record, which main already did, and the Git commands of the worktree
  check (row `p-qhpoiucswb`). That review read the code and the figures; it repeated no run.

## What the reader should not conclude

- The factor 3.7 is for debug builds. The installed release without the change took 6.4 s and 5.3 s on the same day.
- A busy disk still costs time: right after two builds, two runs of the new code took 12.6 s and 8.2 s.

## Runs used

5 of 5, 3 of 3 writing (q-okuhtjbiyr). Two writing runs produced nothing that could be committed, through a fault of the
runner. They were spent in case `wf-run-1798879938354-050e33d2`; the last two runs were made in `wf-run-1798882287533-a175c804`, opened
with only what was left. Its test step was red without naming a test; the same command was green in the pre-land verify
on the same production code, and the cause of that red is not known.

## Lesson

A worker started on an open merge that stages thousands of files always fails: its result record passes the 1 MiB read limit, and the
runner answers `run-control-superseded`, which is not the cause (row `p-qknszvskai`). For a branch far behind main, make a
phase worktree from main and sync the old branch into it: 8 staged files instead of thousands.

## Left behind

- Row `p-cnhxve53hl`: the test that counts the opens, finished as `ledger-open-count-test.patch` but not reviewed or committed.
  The same edit is uncommitted in the phase worktree `261224-0746-git-status-one-journal-scan-p01`, so the keeper will
  not remove that worktree.

## Named debt

None.
