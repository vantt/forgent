# Phase 1 parked on the owner's validateApprove grant

Lead report, 2026-12-20 15:24 (Asia/Saigon).

## What ran

- Footprint widened (ticket `c-18508-1797754074190`, pending until the next checkpoint) to six files:
  `packages/config/rust/tests/golden_standard.rs`, `test/runner/dispatch.test.mjs`,
  `test/runner/herdr-claude-invocations.test.mjs`, `test/runner/herdr-provider-invocations.test.mjs`,
  `test/runner/execution/committed-config-login-stores.test.mjs`, `test/setup/capability-catalog-doctrine.test.mjs`.
  `test/docs/run-doors-doctrine.test.mjs` is judged but not widened: it asserts doctrine text in instructions and
  skill renders, not config-standard content, and is expected to stay unchanged.
- Worktree `/home/vantt/projects/forgent-worktrees/261220-1505-fast-p-e3tmgbbeuw-p01`, branch
  `fast-p-e3tmgbbeuw/p01`, base `0be9e00aba`.
- Case `wf-run-1797754137915-49033788` opened in the proposed frame (8 dispatches, 3 writing, rigor floor high);
  slice list `slices.json` in this directory (one writing slice).
- `judge-ambiguity` passed (unit `unit-run-1797754143739-a2323123`): `decisions-locked` reached.
- `validate-plan`, reviewed (unit `unit-run-1797754261130-705fa828`): producer and reviewer found the slice holds;
  red-team raised two points. Dispositions:
  - "slices.json is untracked": rejected. It is the lead's input, passed by path from the main checkout; propose
    and run read it there. Nothing on the branch depends on it.
  - "golden_standard.rs does not own herdr non-bypass argv or one-executor-per-family": accepted as a fact, and it
    is what the slice adds; the slice brief already says to add, not assume, those Rust tests.
- `validate-plan`, solo, with reason (unit run of ticket `c-23854-1797754927143`): passed. It confirmed nearly every
  assertion is a fact of `core/config-standard/runner.yaml` (the frozen fixture adds only descriptions and the
  default `runner.executor`); caveats carried to the worker: keep the standard halves of the login-store and
  account-id checks as Rust tests, handle the `runner.providers` check explicitly, trim unused imports.
- `fgos gate check p-e3tmgbbeuw --gate validateApprove --cost REVERSIBLE` answers `ask`
  (`size-not-covered`, `open-items`). A lead holds neither `gate ask` nor `gate grant`, so `plan-validated` waits
  for the owner, as it did for plan 261218-2326-fast-p-zbv4rdykvd.

## What lifts it

The owner question named in the plan's parked line. After the grant the lead runs the one writing slice in the
case, reviews the diff with an independent reviewer, runs the pre-land verification of `domains/coding/AGENTS.md`
without the closing gate, lands `fast-p-e3tmgbbeuw/p01` and sets the plan `done`.
