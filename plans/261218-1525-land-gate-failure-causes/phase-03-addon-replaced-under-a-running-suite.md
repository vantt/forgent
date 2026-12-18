# Phase 3: a staged native addon is never moved away under a process that loads it

## Inputs

- `reports/planner-261218-1525-land-gate-failed-causes.md`, group B, and friction `verify-addon-digest-race`
  (2026-12-18 05:10): in one `fgos coding verify` run, 32 of 44 Node failures across `test/git/*.test.mjs` and
  `test/runner/worktree-ports.test.mjs` answered `git-addon-unavailable: digest mismatch`
  (`scripts/lib/native-door.mjs:103`); all 79 tests of those files pass when run alone. Friction
  `test-flake-under-load` (2026-12-17) shows the same code twice in `test/git/e2e-consumer-noncoding.test.mjs`.
- Backlog row `p-v3lldourz3` (opened 2026-12-18 at the close of plan `261218-1003-coach-transcript-read-grant`; its
  closing report names it as follow-up 3): the same failure, 43 tests in `test/git/{land,scoped-commit,worktree,
  land-recovery}` and `test/runner/worktree-ports` during one `fgos coding verify`. Its done-when (two consecutive full
  runs without the error) is part of this phase's verify; the row closes with this plan.
- `scripts/lib/git-addon-stage.mjs`, `publishAddonDirectory`: when the target directory exists and `loads()` answers
  false, it renames the published directory aside and removes it. A `loads()` that fails only because the machine
  is loaded (a timeout) would remove a directory that other test processes are reading.
- `scripts/lib/native-door.mjs`, `loadNativeAddon`: hashes the file named by the manifest it read; a file replaced
  between that read and the hash is a digest mismatch.

## Footprint

`scripts/lib/git-addon-stage.mjs`, `scripts/lib/native-door.mjs`, `scripts/run-rust-dev-host.mjs`,
`scripts/run-tests.mjs`, `docs/platform/git/spec.md`, `test/distribution/native-addon.test.mjs`,
`test/scripts/run-tests.test.mjs`; generated: `packages/git/contracts/mutation-census.v1.json`.

Three paths joined on 2026-12-18. The reproduction named `stageLauncherDoor` in `scripts/run-rust-dev-host.mjs` as
the second writer of the published directory (`reports/phase-03-cause.md`), and moving it onto the stage door is the
fix. `docs/platform/git/spec.md` §20 takes the settled decision (L5, question 6). The census
`packages/git/contracts/mutation-census.v1.json` pins the digests of both scripts, so this branch regenerates it, and
phase 4 regenerates it again on the combined tree (plan.md, hot files).

## Steps

1. Reproduce first: run the files named above in two parallel `node scripts/run-tests.mjs` processes while a third
   process stages the addon for the same checkout (`node scripts/git-addon.mjs` or whatever `ensureAddonForScript`
   calls), and record which code path replaced or removed the file. Write the finding (path, line, sequence) into
   `reports/phase-03-cause.md` before changing code.
2. Fix the cause the reproduction names, inside the existing stage and load doors. The fix must keep both rules
   already in the code: a published directory is never written into, and a process loads exactly one addon file.
   Example shape if `publishAddonDirectory` is the cause: a directory that exists is moved aside only when it is
   proven broken (its manifest or digest is wrong), never when a load probe merely failed or timed out.
3. Add the reproduction as one test in `test/distribution/native-addon.test.mjs` (the file that owns the stage
   door): a published directory that a slow or failing load probe judges is not removed while another process
   holds it. Name why no existing test proves it.

## Verify

- `node scripts/run-tests.mjs test/distribution/native-addon.test.mjs test/scripts/run-tests.test.mjs`: green.
- `fgos coding test run --base <plan branch point>`: green.
- The step-1 reproduction, run again 5 times: no `digest mismatch`.
- Two consecutive full `fgos coding verify --base <plan branch point>` runs in the phase worktree: no
  `git-addon-unavailable: digest mismatch` (row `p-v3lldourz3`). Record both runs in `reports/phase-03-cause.md`.

## Rollback

Revert the phase commit. The staged addon directories under `.fgos/runtime/git-addon/` are a cache; a stale one is
rebuilt on the next stage.
