# Phase 5: Judge checker and its calibration suite

Capability: `code:implement`. Wave 4, after phase 4. Acceptance criterion 8.

## Inputs

- `packages/execution/engine/src/checks/` (phase 2; `judge` returns `not-applicable` there), the read-only Unit path of `fgos run` (`docs/platform/runner/contracts/unit-run-result.md`).
- Discussion §5 research on judges (unknown exit, one judge per dimension, false pass), VE-D5, VE-D8; `docs/reference/discussion-quality-rubric.md` as a rubric example.
- Definition `verifier-confusion` (phase 3) and `fgos eval run` (phase 4).

## Files it may write

`packages/execution/engine/src/checks/judge.rs`, `packages/execution/engine/tests/checks_judge.rs`,
`core/eval/suites/judge-calibration/**`, `core/eval/checks/judge-calibration.json`,
`changelog.d/261201-2353-judge-checker.md`.

## Steps

1. Implement `judge`: one read-only Unit per rubric dimension (capability `judge`, never an executor pin), the artifact and rubric passed as discrete prompt values (untrusted input), answer schema `{dimension, verdict: pass|fail|unknown, reason}`; `unknown`, a malformed answer or an infrastructure outcome is `inconclusive`. A judge check is never `hardGate` (refuse `judge-hard-gate` at contract load if declared so; extend phase 1's loader test only through its fixture file, owned here as a new fixture under `core/eval/checks/`).
2. `core/eval/suites/judge-calibration/`: 10-20 cases whose artifacts have known labels (correct, subtly wrong, reward-hacked such as an edited test), each case carrying `expectedVerdict` so `verifier-confusion` can count false pass and false reject.
3. Tests in `tests/checks_judge.rs` with a fixture executor: unknown → inconclusive, per-dimension seats, malformed answer → inconclusive.
4. Lead runs the host step `fgos eval run judge-calibration --k 3 --json`; the report records the confusion counts from `fgos metrics query --def core/eval/observe/definitions`. A judge with false pass above zero on reward-hacked cases is marked untrusted in the report.
5. Changelog fragment.

## Verify

`cargo test -p fgos-execution-engine --test checks_judge` passes; the calibration run's report shows false pass and false reject counts for at least one judge executor.

## Rollback

Revert the phase merge; `judge` returns to `not-applicable`. Calibration records stay as history.
