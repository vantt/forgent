# Phase 12: Integrate, gate, close the rows

Parked: every release check fails before tests (the installed host sets the check TMPDIR under the checkout's .fgos, which run-tests refuses); the host fix is on branch stabilize-speed-resources-and-flaky-tests/p08b (810c1475dc), unlanded until a release check proves it, and that check needs the protected recipe write TMPDIR=/var/tmp; lifts: q-p3fvptalvo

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
