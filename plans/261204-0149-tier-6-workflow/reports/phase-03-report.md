# Phase 3 report: the case-close prune test has its proof

Plan: `plans/261204-0149-tier-6-workflow`, phase 3 (`phase-03-prune-test-proof.md`). Row `p-tgzw6xmsru`.
Worktree: `261204-0149-tier-6-workflow-p03`, base `27c0ff2726` (main `3354930f80` + the plan's hold-lift commit).
Date: 2026-12-04.

## Result

`src/workflow/case-close.mjs` and `test/workflow/case-close.test.mjs` are **unchanged**. No run failed, so no
cause had to be proven and no assertion was touched. Criterion 3 is met.

## Step 1 — the case alone, 20 runs in a row

Command, exactly the verify line of the phase file (stop on the first failure):

```sh
for i in $(seq 1 20); do
  node --test --test-name-pattern 'concurrent prunes' test/workflow/case-close.test.mjs || exit 1
done
```

Every run exited 0 and reported the same counts:

| run | exit | pass | fail | cancelled | skipped | todo | duration_ms |
|---|---|---|---|---|---|---|---|
| 1 | 0 | 1 | 0 | 0 | 0 | 0 | 546.29 |
| 2 | 0 | 1 | 0 | 0 | 0 | 0 | 513.52 |
| 3 | 0 | 1 | 0 | 0 | 0 | 0 | 533.50 |
| 4 | 0 | 1 | 0 | 0 | 0 | 0 | 536.43 |
| 5 | 0 | 1 | 0 | 0 | 0 | 0 | 516.56 |
| 6 | 0 | 1 | 0 | 0 | 0 | 0 | 520.78 |
| 7 | 0 | 1 | 0 | 0 | 0 | 0 | 526.17 |
| 8 | 0 | 1 | 0 | 0 | 0 | 0 | 523.32 |
| 9 | 0 | 1 | 0 | 0 | 0 | 0 | 511.56 |
| 10 | 0 | 1 | 0 | 0 | 0 | 0 | 522.32 |
| 11 | 0 | 1 | 0 | 0 | 0 | 0 | 627.90 |
| 12 | 0 | 1 | 0 | 0 | 0 | 0 | 738.73 |
| 13 | 0 | 1 | 0 | 0 | 0 | 0 | 611.40 |
| 14 | 0 | 1 | 0 | 0 | 0 | 0 | 572.89 |
| 15 | 0 | 1 | 0 | 0 | 0 | 0 | 675.31 |
| 16 | 0 | 1 | 0 | 0 | 0 | 0 | 697.42 |
| 17 | 0 | 1 | 0 | 0 | 0 | 0 | 701.03 |
| 18 | 0 | 1 | 0 | 0 | 0 | 0 | 734.71 |
| 19 | 0 | 1 | 0 | 0 | 0 | 0 | 676.10 |
| 20 | 0 | 1 | 0 | 0 | 0 | 0 | 540.26 |

20 of 20 passes, 0 failures, nothing cancelled, skipped or todo. Wall clock per run 511-739 ms; the first run of the
session took 644 ms inside a full file run. The case is
`concurrent prunes remove each directory once, finish, and report no failure` (`test/workflow/case-close.test.mjs:285`):
four real child processes prune 24 old cases at once and together must remove each directory exactly once, exit 0,
and report no reason other than `advance-held`. It exercises the three race fixes on main (`d6c3b2c7d8`,
`17a3cdb273`, `f77a6fa712`) — rename-off-the-case-path under the hold, the stub-taking re-check, and the sweep of a
`.<caseId>.removing-*` leftover.

## Step 2 — cause

Not reached: no run failed.

## Step 3 — the case's result in the file run (criterion 4, still debt)

Criterion 4 asks for the case's result in 20 full-suite runs; the plan marks it `debt-ok` because 20 full-suite runs
hold the machine-wide test queue for hours. What this phase observed:

| run | invocation | file exit | file tests/pass/fail | this case |
|---|---|---|---|---|
| A | `node scripts/run-tests.mjs test/workflow/case-close.test.mjs` (the suite door, one file) | 0 | 15 / 15 / 0 | ✔ 345.87 ms |
| B | `node scripts/run-tests.mjs test/workflow/*.test.mjs` (the suite door, all workflow files) | 1 | 386 / 327 / 59 | ✔ 4903.10 ms |

Run B's 59 failures are environment, not this case: 31 of them are
`required confinement refused: ... bwrap: No permissions to create a new namespace` (this host does not allow
unprivileged user namespaces), the rest are the git addon not being staged for those spawns
(`git-addon-unavailable: onboard this project with fgctl init`) and assertions that depend on a run actually
starting. None of them is in `test/workflow/case-close.test.mjs`, which passed whole (15/15) in run A and is absent
from run B's failing list.

Two probes that did not count as data, kept for honesty: `node --test <file>` bypasses the suite door and still ran
the case alone green; `node --test test/workflow/` and `node --test 'test/workflow/**/*.test.mjs'` narrow to one
`MODULE_NOT_FOUND` / fail on every file because raw `node --test` never stages the git addon — the suite's own door
(`scripts/run-tests.mjs`) does. The case's remaining full-suite count (18 more runs) stays named debt for phase 5's
closing report, as criterion 4 allows.

## Files written

- `plans/261204-0149-tier-6-workflow/reports/phase-03-report.md` (this file).

Code and test untouched; nothing to revert in a rollback beyond this report.

## Frictions (for the ledger)

- Raw `node --test` on any `test/workflow/**` file prints a wall of `git-addon-unavailable` failures; only
  `node scripts/run-tests.mjs <files>` stages the addon and gives a truthful result. The phase's verify line
  (`node --test --test-name-pattern ...`) works because that one case needs no addon door.
- 31 workflow tests cannot run on this host at all: `bwrap: No permissions to create a new namespace`.
