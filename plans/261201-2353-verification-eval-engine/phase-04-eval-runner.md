# Phase 4: Eval runner and the fgos eval verb

Capability: `code:implement`. Wave 3, after phases 2 and 3. Acceptance criteria 3, 4.

## Inputs

- Phases 1-3: `check_contract` loader and `freeze_digest`, the verify door, the two record kinds.
- Workflow: `docs/platform/workflow/spec.md`, `src/workflow/runner.mjs`, `src/workflow/units-source.mjs`, `src/workflow/case-start.mjs`, `src/workflow/case-frame.mjs` and `src/workflow/case-admission.mjs` (`seatLaunchCeiling`: the frame budget is the ceiling door, not a new ledger).
- The private machinery to generalise: `test/live/mailbox-behaviour.live.mjs` (freeze of `preregistration.json`, pinned worktree, ledger and `ceilingProblem`), `scripts/lib/mailbox-behaviour-run.mjs`, `scripts/lib/mailbox-behaviour-score.mjs`. Read for behaviour; do not edit them here (phase 7 moves them).
- Confinement: `docs/platform/agent-confinement/`, `packages/execution/engine/src/confinement/policy/`.
- Verb wiring precedent: plan `plans/261130-0940-any-agent-row-and-planner-claim/` phase 3 (host route, manifest, registry, grants).
- Config rule: a new key only in `core/config-standard` and `core/config-schema`.

## Files it may write

`src/workflow/eval/**`, `test/workflow/eval/**`, `test/e2e/eval-runner.test.mjs`, `core/config-standard/eval.yaml`,
`core/config-schema/eval.schema.yaml`, `packages/execution/engine/src/confinement/policy/**`,
`packages/execution/engine/tests/confinement_policy.rs`, `apps/fgos/src/main.rs`, `apps/fgos/src/routing.rs`,
`apps/fgos/src/cli_projector.rs`, `packages/host-runtime/contracts/command-manifest.json`,
`packages/host-runtime/contracts/command-routes.json`, `packages/host-runtime/contracts/command-route-annotations.json`,
`packages/host-runtime/rust/src/catalog.rs`, `src/cli/command-registry.mjs`, `test/rust-host/command-routes.test.mjs`,
`test/cli/subcommand-flag-drift.test.mjs`, `packages/session-host/contracts/head-permissions.v1.json`,
`packages/session-host/rust/tests/permissions.rs`, `packages/component-authority/model/doors/eval-run.yaml`
(through `fgos authority declare --kind door`), `docs/platform/workflow/spec.md`, `changelog.d/261201-2353-eval-run.md`.

## Steps

1. Config: `eval.maxTrialLaunches` (integer, default 60) in the standard and the schema.
2. `freeze`: load the suite through the native loader, copy suite, contracts and grader files into `.fgos/runtime/eval/<evalRunId>/`, write the digest once; `run` refuses `suite-not-frozen` or `suite-changed-since-freeze` when the digest no longer matches.
3. `run`: compute `cases x k x seat launches`; above `eval.maxTrialLaunches` refuse `eval-ceiling-exceeded` before any start. Otherwise open one Workflow case whose frame budget is that count and whose units are the trials (one Unit per case x trial, read-only or with `--writes` inside a fresh linked worktree from the pinned revision, `capability` from the case). `--baseline no-skill` runs the same trials with the suite's subject skill withheld from the seat's start context. `--affected-by <ref>` selects suites whose `subjects` match `git diff --name-only <ref>...HEAD`.
4. After each trial, call the verify door with the case's contract against the trial's worktree and transcript (graders run outside the trial seat), and write `fgos.eval.check` and `fgos.eval.trial` records through the record door with `subjectRev` = the blob digests of the subject files at the pinned revision.
5. Keep the frozen copy out of the trial: confirm the bwrap policy hides `.fgos/runtime/eval/`; if not, add it to the hidden roots in `confinement/policy` and prove it in `tests/confinement_policy.rs`.
6. Verb `fgos eval run|freeze|list` routed by the host to `src/workflow/eval/`; one `lead` grant row for `eval run` and `eval list`; `fgos authority declare --kind door` for `eval-run`.
7. Tests: unit tests under `test/workflow/eval/` (ceiling, freeze, affected-by selection); `test/e2e/eval-runner.test.mjs` with a fixture executor registered in the test's own config (never a product flag): a 2-case x k=3 suite runs six trials and writes records; a ceiling of 5 refuses before start; a fixture agent that reads the frozen case path and one that writes it both end `fail` with the refusal as evidence.
8. Workflow spec section "Eval runs" and the changelog fragment.

## Verify

`node --test test/e2e/eval-runner.test.mjs test/workflow/eval/*.test.mjs test/rust-host/command-routes.test.mjs test/cli/subcommand-flag-drift.test.mjs`,
`cargo test -p fgos-execution-engine --test confinement_policy`, `cargo test -p fgos-session-host --test permissions` pass.

## Rollback

Revert the phase merge; frozen copies under `.fgos/runtime/eval/` are scratch and can stay. Records already written remain valid kinds of phase 3.
