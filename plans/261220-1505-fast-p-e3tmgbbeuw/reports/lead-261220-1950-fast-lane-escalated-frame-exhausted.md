# Fast lane escalated: the case frame ran out before the one fix unit

Lead report, 2026-12-20 19:50 (Asia/Saigon).

## Outcome

The plan is `withdrawn` and goes the full path. The work itself is done and reviewed. It waits on one rustfmt pass and
a sync with main, and the case has no dispatch left to run them. Escalation event `74a26a159387a930`
(`fast-lane-escalated`) is raised for the supervisor.

## What ran

- Implement unit `unit-run-1797763342991-d5afad98` (ticket `c-22239-1797763340461`) settled `blocked:completed-pass`.
  It committed `96a52aa155` on `fast-p-e3tmgbbeuw/p01`, adding 22 Rust tests in
  `packages/config/rust/tests/golden_standard.rs`. Their filter `cargo test -p fgos-config --test all golden_standard`
  passed, 24 tests. Three Node files were deleted (herdr-claude-invocations, herdr-provider-invocations,
  committed-config-login-stores) and two were trimmed (dispatch, capability-catalog-doctrine).
  `test/docs/run-doors-doctrine.test.mjs` was judged as kept unchanged, because it asserts doctrine text and not
  config content. The worker blocked only because its sandbox refused `fgos coding test run`.
- An independent review (general-purpose subagent, read-only) checked the diff `origin/main...96a52aa155` against the
  slice. It found no blocking issues: every moved standard-content assertion has a Rust test that asserts no less,
  with non-empty guards added.
- Pre-land verify `fgos coding verify --base origin/main` failed at the format check. The file
  `golden_standard.rs` has three rustfmt hunks, near lines 451, 632 and 662. Verify evidence could not be written from
  the lead sandbox (`verify-evidence-unwritable`, read-only `.fgos/runtime`).
- Fix unit (rustfmt only, `--sync main`; the branch is 52 commits behind) was refused at admission:
  `frame-exhausted: the approved frame has no dispatch left`. The 8-dispatch frame was mostly spent by two validate
  passes that a reviewer seat's invalid claim refused. Friction recorded as `fast-lane-frame-spent-before-fix-unit`.

## Review dispositions

| Finding | Disposition | Evidence |
|---|---|---|
| `test/suite-baseline.json` still lists the three deleted files | rejected as blocking | It holds per-file timing data (`fileCpu`) only; the next timing capture refreshes it |
| `docs/platform/secrets/spec.md:66,269` cite the deleted herdr-claude test | deferred | Outside the footprint; row `p-vbl3zapcjv` (discovered from `p-e3tmgbbeuw`) |
| The fixture half of the `providers` check was retired without a code comment | accepted as report text | Retired: it pinned a frozen fixture copy only; the standard half is `golden_standard.rs:353` |
| Account-id test has no own `checked > 0` guard; DRY of `standard_runner()`; loose xai trust-store check | deferred (nits) | Covered in practice by the guard at `:390`; not blocking |

## Kept

Worktree `/home/vantt/projects/forgent-worktrees/261220-1505-fast-p-e3tmgbbeuw-p01`, branch `fast-p-e3tmgbbeuw/p01`,
tip `96a52aa155`. Nothing was deleted.

## Next on the full path

1. Run rustfmt on `golden_standard.rs`, then rebase onto main.
2. Run `fgos coding test run --base origin/main` for the two kept Node files and the rest of the pre-land verify,
   from a seat that can write the evidence.
3. Land `fast-p-e3tmgbbeuw/p01`.

This needs either a new frame for case `wf-run-1797754137915-49033788` or a fresh case.
