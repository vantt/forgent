# Phase 4: name every platform gap

## Inputs
- [The baseline](reports/planner-261217-2011-macos-failure-baseline.md): the exact tests and their cause.
- The four rows: p-l3hszu75mw (Git WAL), p-udfc3pk6f2 (Event Store), p-ciwn2xwl4i (lock driver), p-gl243nld2h
  (confinement). Check each with `fgos backlog show <id>`; a gap whose row is already done gets no entry and no tag.
- `test/cli/run-verb.test.mjs`: the existing Windows skip reason for the same missing sandbox, as the wording to follow.

## Files it may write
The phase 4 files of the plan's phase table, and no others.

## Steps
1. `test/helpers/macos-gaps.mjs`: a frozen table of four entries, `git-wal`, `event-store`, `lock-driver` and
   `confinement`, each with the refusal a person sees on macOS and its row id. `macosGap(...names)` returns `false` off
   macOS and when none of the names is in the table; otherwise a skip reason such as "macOS has no Git WAL yet
   (git-wal-unsupported): p-l3hszu75mw". A name that is not one of the four known names throws, so a typing mistake
   cannot pass. Keep the known names apart from the open entries, so that deleting an entry lifts its tags and does
   not break them. Platform is a parameter with a default, so the test can ask for either.
2. `macos-gaps.test.mjs`: the reason names the cause and the row; off macOS the answer is `false`; an unknown name
   throws; a known name with its entry removed gives `false`.
3. Tag each test the baseline lists under a gap: `{ skip: macosGap('git-wal') }`. Where a `skip` exists already, write
   `existing || macosGap(...)`. The three `closing-block` tests take both `git-wal` and `event-store`.
4. A test made in a loop: if every round is listed, tag the loop's test; if only some are, tag only those rounds.
   Never tag a whole file or a test that passed.
5. `release-tree.test.mjs`, first test: take the expected target from `manifestTargetForHost()` instead of the
   two-platform literal. The table's values are owned by `test/rust-host/release-targets.test.mjs`. The later test in
   this file takes the `event-store` tag.
6. Write `reports/gap-tags.md`: each baseline line under a gap, its tag, and the line it now has. The counts must add
   up to 132: 95 + 14 + 3 + 5 + 15.

## Verify
- `node scripts/run-tests.mjs` over the touched test files passes on Linux, with the same number of skipped tests as at
  the branch point. Record both numbers in `reports/gap-tags.md`.
- `fgos coding test run --base <branch point>` passes.

## Rollback
Revert the phase commit.
