# Closing report: the cleanup.ttlDays doc line has its Default sentence again

The fix is on main: commit f461d0e7fe, landed as 4624e5e5c0. It appends ` Default: 7.` to one doc line in
`core/config-standard/cleanup.yaml`; no test or schema changed. This removes the failure that stopped release run
c-2643413-1798202706646. No new release check was run here: a fast plan runs none.

## Acceptance criteria

| Criterion | Result | Evidence |
|---|---|---|
| 1. The line equals the render and the registry tests pass unchanged | met | `cargo test -p fgos-config --test all registry_defaults`: 1 of 3 failed before the edit, 3 of 3 passed after (producer of unit-run-1798204900995-93a16237; the passing run repeated in unit-run-1798205115827-1afda71d) |
| 2. Pre-land verification passes before the land | met | `fgos coding verify --base origin/main` on f461d0e7fe: plan-contract, authority, fmt, citations and tests all exit 0 (ticket c-5741-1798205114944) |

## Deviations

- **The implementation unit is recorded as failed.** Its openai red-team seat hit the Codex usage limit and wrote no
  report, so the unit settled `execution-failure:infra-no-report`. Producer, reviewer and the harness verify passed.
  A read-only adversarial review replaced that seat and had no findings; a separate review of the diff had none either.
- **Case wf-run-1798204774111-af24c2f3 is still open.** Because of that failed unit its `child-verified` milestone was
  never reached, so I did not close it.
- **Regeneration was checked, not run in the branch worktree.** The worker skipped it. In a scratch clone of the commit
  `cargo fmt`, `build:skills` and the one-door scan changed nothing, and `fgos coding authority render --check` on the
  worktree reported no drift.
- **The proposed test command named no real target.** `--test registry_defaults` came from `slices.json`; the file is a
  module of the `all` target.

## Left behind

The worktree `261225-2017-fast-p-lh4sltuscs-plan` and its branch stay for the keeper. No debt and no follow-up row.
The usage-limit failure is recorded as friction under `codex-usage-limit-read-as-infra-no-report`.
