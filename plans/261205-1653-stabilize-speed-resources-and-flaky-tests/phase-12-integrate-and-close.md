# Phase 12: Integrate, gate, close the rows


Capability: `code:test`. Depends on phases 1-11.

## Inputs

The plan's `plan.md` (rows table, criteria), `reports/phase-06-tests.md`, `reports/phase-11-measurements.md`, the owner's
answers to the plan's three questions.

## Files

`reports/**`, `changelog.d/**`, the row files named in the plan's frontmatter under `plans/backlog/`.

## Steps

1. Merge the phase branches into one integration worktree; run `fgos release check --worktree <integration worktree>`.
   Red: fix through the owning phase, never by weakening a test.
2. One `changelog.d/` fragment for the user-visible changes (capacity floors, and on the owner's answers the memory cap,
   the land cargo-test gate and the run retention).
3. Rows: the phase rows `done` with their commit; p-2jadgugfkp and p-uagjwlfowo closed with the plan's evidence; the
   phase-11 rows closed or kept open per the report; an owner-gated row whose answer was B or C, or no answer, kept open
   with that recorded.
4. Tell the supervisor that phase 1 of draft plan `261117-0831` is done by this plan (p-wwegrs5c6e).
5. Closing report in `reports/`: per row status and evidence; the additions for the owner (build once and download,
   a wait record, moving the CLI's verbs off `bin/fgos.mjs`), each with problem, evidence and benefit; named debt for
   any debt-ok criterion not met.

## Verify

The release check is green; every row in `source` shows its new status on main.

## Rollback

Revert the integration merge; row edits revert with their commit.

## Carried in from earlier phases (lead, 2026-12-07)

A confined seat could not run these, so the integrated unconfined run must (results go in the closing report):

- Phase 6: `node --test test/setup/instruction-projections.test.mjs` in the integration worktree passes; with one line of
  the AGENTS.md managed block changed and staged, the linked-worktree test fails (restore after); in the main checkout it
  skips. `node --test test/scripts/mailbox-live-confined.test.mjs` runs the "two heads in two sandboxes" test (not
  skipped) and passes 20 runs in a row under load on the shipped 100 ms config.
- Phase 8: `node --test test/scripts/run-tests.test.mjs` passes.
- Phase 11, row p-5d2e1c9a: one `test/rust-host` run under `umask 002` and one under `022`; a seat refuses any command
  that sets a umask. p-gjurdvd6a7, p-tgzw6xmsru and p-x2ta6ba5aj read from this phase's release check.
- Phase 5: the gc case of `test/rust-host/fgctl-upgrade.test.mjs` keeps its hidden-argv sensitivity as named debt
  (q-utf5q4rzfn A); p-k4tf5aerpc stays open.

## Progress (lead, 2026-12-07)

- The p08b host fix (host default check TMPDIR under /var/tmp) is dropped: the recipe's own `TMPDIR=` overrides it,
  and its `/var/tmp` default broke the same tests. Its worktrees p08b and p12 go to the supervisor for removal.
- Integration tree is main itself (every code phase landed). Release check c-9755 on cbcd9a7533 was red on: the
  `cli_tests` sweep route missing phase 10's `pruned` field, and two npm tests failing with EDQUOT on `/tmp/r`.
- Landed ac4293f99e: `head_request.rs` requires the numeric gate `memory.max` only for a scope the step made itself
  (supervisor report: it panicked under an outer gate scope); `cli_tests` expects `pruned: []`.
- Landed 11398db701: three tests no longer assume TMPDIR lies under `/tmp` (confinement herdr `/tmp` vector builds its
  fixture under `/tmp`; event-store integrity case waits for seal children before planting its record; mailbox
  two-head test keeps its base under `/tmp`). Proved under the default TMPDIR in the seat; the `/var/tmp/r` proof is
  the next release check.
- Next: after the recipe write, one `fgos release check` on a main worktree (not while another lead's check runs),
  then steps 2-5 (changelog, rows, closing report).
- 2026-12-07 22:10: release check c-1749 on main 4eba2dd068 from worktree `-p12r` (the recipe back on /var/tmp/r, 19796baf0b):
  npm test green (6697 tests, 6670 pass, 0 fail, 27 skipped; the EDQUOT is gone); authority check green;
  `cargo test --workspace` timed out at `RELEASE_STEP_TIMEOUT` (30 min) with no failed test, while
  `wal::tests::ten_thousand_terminal_operations_have_no_record_directories` (fgos-git) was still running. Verdict:
  environment. The test's scratch root is `std::env::temp_dir()`, one fsync takes 5.3 ms on this disk (dd, 500 dsync
  writes, 2.66 s) and about 0 on tmpfs, and the cargo step finished in time on /tmp/r before. Owner question
  q-nlnb3a7zf6 (A: cargo step on /tmp/r, npm stays on disk) replaces q-lfb33ox4qv, which is moot since 19796baf0b.
  Phase 9 stays parked on the owner's own `land.gates` write (q-u2iwvx2cct, acked, not yet in `.fgos/config.yaml`).
- 2026-12-08: q-nlnb3a7zf6 cancelled (the cargo step is back on /tmp/r, d74ba089a3). Release check c-3064 on
  bcccc470f7: cargo green, npm red only on the merge-gate no-wait wall-clock bound (p-3s3x2sjk7e), fixed in
  c406043470 (footprint widened, criterion 12). Release check c-11345 on c406043470: green (npm 6670 pass, 0 fail;
  cargo 5457 passed; authority green). Closing report `reports/lead-261207-2312-closing-report.md`; rows and the
  changelog fragment landed from branch p12e. Phase 9 closed on its landed test; p-sejldapfcy waits for the owner's
  `land.gates` write. Criterion 6 partly met; q-cgrf5wfwr6 asks whether to reopen phase 6 (default: keep
  p-wwegrs5c6e open).
