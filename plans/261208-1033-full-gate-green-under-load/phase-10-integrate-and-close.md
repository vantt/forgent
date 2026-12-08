# Phase 10: integrate, two green gates, measure and close

Rows: all `source:` rows of `plan.md`; p-3s3x2sjk7e and p-gjurdvd6a7 are closed here.

## Inputs

- The branches of phases 1-9 and their reports under `reports/`.
- p-3s3x2sjk7e: fixed by fa5fe80ec3 (2026-12-07 23:02) after release run c-1384952 (21:11); confirm the case
  passes in this phase's gates.
- p-gjurdvd6a7 row (two gates meeting; warm `npm test` time against the cold 1435 s).

## Footprint

`plans/261208-1033-full-gate-green-under-load/**`, `changelog.d/261208-1033-full-gate-green-under-load.md`, and any
path a wave-1 phase handed over through `needsWrites` (listed in its report), added to `plan.md` `footprint` in the
same commit.

## Steps

1. Merge the nine phase branches into one integration worktree; resolve conflicts (none expected: footprints are
   disjoint).
2. Write the changelog fragment: land refuses an unrunnable `--test` path; the gate seat refusal names its holder;
   a writer unit does not pass with unparsable source; gates run with tracked `.fgos` files present and a scrubbed
   environment.
2b. Criterion 14: reorder `.fgos/config.yaml` `land.gates` so the cheap gates (`cargo fmt --all --check`,
   `node scripts/export-command-selectors.mjs --check`) run before the node run-tests gate and `cargo test {crates}`,
   so a red cheap gate refuses before the expensive ones; fix the config-doc-drift `fgos config check` reports at
   `land.gates` with its refresh-docs repair.
3. Wait until the machine is idle (no other release check or land gate running: `fgos supervisor plans` and the
   gate seat); run `fgos release check --worktree <integration worktree>` twice in a row. Record both ticket ids,
   durations and results.
4. A red: name the test and the log line. If it is a case this plan owns, send it back to its phase. If it is
   outside this plan, open a backlog row with `fgos backlog add --input -` carrying the log line, and run again only
   once the cause is understood.
5. p-gjurdvd6a7: start a second `fgos release check --worktree` while the first runs; record that it waits or
   refuses `gate-lane-busy` naming the holder, that both build into the shared land target, and that no check
   checkout is left; record the warm `npm test` time.
6. Closing report `reports/lead-<stamp>-closing-report.md`: each acceptance criterion with its evidence, named debt
   for any debt-ok criterion not met, and the RUL104 ideas (flake register; seat queue order if phase 4 found none).
   Ask the secretary to close the rows this plan finished.
7. Land the integrated branch with `fgos land <branch>`.

## Verify

Two consecutive green `fgos release check --worktree` tickets; `node scripts/plan-contract-check.mjs --plan plans/261208-1033-full-gate-green-under-load` exits 0.

## Rollback

Revert the land commit on main; the phases' commits go with it.
