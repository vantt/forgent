# Phase 4 report: macOS binds CI and the release

## What changed

- `.github/workflows/ci.yml`, job `cross-os-macos`: no crate is excluded any more (`fgos`, `fgos-mailbox`,
  `fgos-execution-engine`, `fgos-run-supervisor`, `fgos-distribution`, `fgos-workflow` all came off; phases 2 and 3
  proved each green on a macOS runner). The step first runs `cargo build --locked -p fgos --bin fgos` (run-supervisor and
  `fgos` tests start the debug host), then `cargo test --locked --workspace --no-fail-fast`. The stale exclusion comment
  is replaced by one that states the rule for any future exclusion (cause and row). `continue-on-error` is gone from the
  macOS leg; Windows keeps it.
- `.github/workflows/release.yml`, publish gate: the macOS filter is removed, so `cross-os (macos-latest)` is a deciding
  job like every Linux job (only `success` passes; failure, cancelled, skipped and unknown refuse). Windows logic is
  unchanged; the "macOS is not published" release note is removed (no macOS asset exists, and a red macOS now refuses).
- `docs/platform/packaging-distribution/spec.md`: Proof and "CI legs" paragraphs say macOS is required and Windows advisory,
  record the closed exclusion list as history, and name the one-commit rollback.
- `changelog.d/261220-1049-macos-ci-green.md`.
- Tests that owned the old behaviour, updated in the same change (not in the phase footprint, but they would fail
  otherwise): `test/repo/ci-workflow-advisory-legs.test.mjs` (Windows advisory, macOS must not set `continue-on-error`,
  no leg is needed by another job) and `test/scripts/release-packaging.test.mjs` (a red, cancelled, skipped or unknown
  macOS leg now refuses an rc; a red Windows build still drops Windows and ships the rest).

## Proof: CI run 50599606668 on main (8ad460b78c), job `cross-os (macos-latest)` (156135669860)

- `cargo test` step (host build + whole workspace, nothing excluded): success.
- `npm test`: `# pass 1401`, `# fail 1`. The one failure is `test/scripts/check-decision-citation-drift.test.mjs`
  "CLI run against the real repo root, with the checked-in baseline, exits 0": two backlog rows written by another session
  (`p-e6l64hhbvn`, `p-wffrf4225r`, commits 099882cd77 and fbd45576da) cite `D5` and `ADR0020` without a gloss. It is not
  macOS-specific: `test shard (3/5)` on Linux fails on the same test in the same run, and so does `cargo (workspace)` on
  Linux for an unrelated clippy error (`unused mut` in `packages/supervision/rust/tests/standing_order_source.rs:206`).
  So on that commit macOS reached the same state as Linux: red only for trunk reds that are not the plan's.
- Decision: kept macOS bound (no crate I took off the exclusion list failed). Until those two trunk reds are fixed the
  required macOS leg, like the Linux jobs, shows red on main. The leftover `left-by-a-killed-file*: 1` line is the
  inner-runner log noted in phase 1, not a failure.
- Local: gate and advisory-leg logic checked (the release-packaging gate cases pass; the advisory-leg predicate was run
  against the parsed ci.yml and the broken variants). The advisory-leg test file itself needs the native addon and was
  not runnable on this machine from a worktree; CI Linux shards run it.

## Concerns carried from phases 2 and 3

- `FGOS_MAILBOX_ADAPTERS_CONTRACT` (phase 3): a test seam in the product binary, kept. It skips no check; it only
  makes the hook facts the tests state the ones the product believes. Alternative: gate the `mailbox_routes` process
  tests to Linux, losing the macOS wiring proof. Owner may prefer the gate.
- About 45 `apps/fgos` test files and cases are still gated to Linux for a reason that no longer holds (row
  p-ioqxauopot), so macOS green proves less than Linux green until that lands.
- Hook facts for macOS are unmeasured: mailbox hooks and nudges stay quiet-as-untested on macOS in the product.
- `fgos-distribution` flake: 1 red in 28 runs before the fix, 7 of 7 after; other `Scratch` helpers in
  `packages/distribution/rust/tests` and `cli_tests::fresh_dir` still name directories from the clock alone.
- Case-insensitive-filesystem tiebreak cases (execution-engine) are proven on Linux only.
- Event Store `publication-borrow-unavailable` flake (p-f2bllhvhxm, criterion 4, debt-ok) was not reproduced in this
  phase; no measured rate recorded here.
- The macOS leg is now binding, so a macOS flake blocks both main CI and a release candidate. Rollback: restore
  `continue-on-error: true` on the leg and the macOS exclusion in the gate, one commit.
