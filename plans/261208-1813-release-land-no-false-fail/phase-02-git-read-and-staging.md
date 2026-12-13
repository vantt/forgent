# Phase 2: Source-set git read cause and virgin staging

Row: p-7ww4jlg745. Capability: `code:implement`.

## Prior art (already on main, reused)
- `git-timeout` names step and per-step times (`StepTimes`, `packages/git/rust/src/driver.rs`; commit `365e704852`); the
  deadline covers only the run step, so a timeout proves the time went into the Git child.
- `buildRustDistribution` (`scripts/build-rust-distribution.mjs`) removes what a failed stage created.
- What is missing: a measured cause for the 2026-11-23 `Refused: git-timeout` of `listLegacyNodeSourceFiles` ->
  `fgos internal source-payload` (`packages/distribution/rust/src/source_payload.rs`) -> `inspect_command`
  (`packages/git/rust/src/inspect.rs`, fixed 30 s), and a proof that a failed stage leaves a virgin directory.

## Inputs
- `plans/backlog-archive/p-7ww4jlg745-git-inspect-reads-time-out-under-host-load.md` (all of it).
- `packages/git/rust/src/inspect.rs` :225-240 (`inspect_command`), the paged `status` reads in `source_payload.rs`
  :118-190 (index-moved retry), `packages/git/rust/tests/inspect.rs`.
- `docs/platform/git/spec.md` section on step timing (decision history, 2026-12 tier-2 entry) and the Inspect policy.
- `scripts/build-rust-distribution.mjs` :224-250 (`buildRustDistribution`), :126 (`listLegacyNodeSourceFiles`),
  `test/rust-host/release-tree.test.mjs`.

## Footprint
`packages/git/rust/src/inspect.rs`, `packages/git/rust/tests/inspect.rs`, `packages/distribution/rust/src/source_payload.rs`,
`scripts/build-rust-distribution.mjs`, `test/rust-host/release-tree.test.mjs`, `docs/platform/git/spec.md`,
`plans/261208-1813-release-land-no-false-fail/reports/git-timeout-cause.md`,
`changelog.d/261208-1813-release-land-no-false-fail-git-read.md`.

## Steps
1. **Measure first, no code.** With the host load above 6 (use the machine's present load; do not generate any),
   run `fgos internal source-payload <root> --protocol 1` against the main checkout 10 times and capture, for each run,
   the step times a `git-timeout` carries (prepare, spawn, run) and, where it is not a timeout, the wall time. Also time
   each inspect call the payload makes (`tracked_paths`, `status` untracked=all, ignored read) separately by running the
   same Git commands under `time`. Candidates to separate: lock wait (`require_floor`, `preflight`, worktree-admin or
   hot-record contention), spawn queue, one inspect call re-run by the index-moved retry loop (every retry restarts the
   whole 30 s budget? or each page?), start-up of the host. Write the table into `reports/git-timeout-cause.md` and name
   the cause. If nothing reproduces, record the numbers and stop at the diagnosis: skip steps 2-3, keep step 4, and raise
   one batched owner question (the criterion stays open).
2. **Fix at the measured cause**, inside the existing door (`inspect_command` / the payload's paging). No retry wrapper,
   no longer deadline, no new config key. If the cause is a wait on a lock or a spawn queue outside the run step, the
   refusal must name that step (extend the existing `steps` detail only if the wait is not already one of
   prepare/spawn/run).
3. **One owning proof** in `packages/git/rust/tests/inspect.rs`: reproduce the slow step (a fixture that delays that step)
   and assert the read finishes, or refuses `git-timeout` with the step named in the detail. Title states the behaviour
   in words; no plan ids or phase numbers in names or comments.
4. **Virgin staging proof.** In `test/rust-host/release-tree.test.mjs` add one case (unless an existing case already
   owns it: `rg "virgin\|non-empty directory" test`): call `buildRustDistribution` with a `buildAddon` that throws after
   `outDir` exists, assert `outDir` is absent or empty afterwards, then call it again with a working stub into the same
   `outDir` and assert it stages. If it fails, fix `buildRustDistribution` (the cleanup must also run when the failure
   comes from `listLegacyNodeSourceFiles`).
5. Spec: add the measured cause and the rule it implies to `docs/platform/git/spec.md` decision history (one entry).
6. Changelog fragment `changelog.d/261208-1813-release-land-no-false-fail-git-read.md` (`- Fixed:`), only if a user can see
   the difference (a refusal naming a step, or the read no longer timing out); otherwise omit it and say so in the report.

## Verify
`cargo test -p fgos-git --test inspect` and `node scripts/run-tests.mjs test/rust-host/release-tree.test.mjs` green.
Pass: the new inspect case and the virgin-staging case pass; existing step-timing cases unchanged.

## Rollback
`git revert` the phase commit.
