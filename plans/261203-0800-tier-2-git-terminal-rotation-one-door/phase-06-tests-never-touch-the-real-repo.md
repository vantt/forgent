# Phase 6: Tests never touch the real repository

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-rx55njw5fq`.

## Inputs

- `plan.md` Outcome 6, criterion 6; the row (Done when, and its Notes: the main checkout had `core.bare=true` and a
  `linked` worktree registration pointing into a deleted `fgos-commit-death-*` temp dir on 2026-12-01).
- `scripts/run-tests.mjs:150-157,184` (`TEST_ENV_KEYS`/`TEST_ENV_PREFIXES` already drop `GIT_*`, since `f2c833f2df`);
  owning test `test/scripts/run-tests.test.mjs:412`.
- `scripts/lib/test-git-config-guard.mjs:75-109` (blocks only `git config` writes).
- `test/git/commit-parent-death.test.mjs:25-27`: `execFileSync` with the inherited env, then `worktree add ... linked`.

## Files it may write

`scripts/run-tests.mjs`, `test/scripts/run-tests.test.mjs`, `scripts/lib/test-git-config-guard.mjs`,
`test/git/commit-parent-death.test.mjs`, and its report.

## Steps

1. Find the cause first: reproduce with `GIT_DIR`/`GIT_WORK_TREE` set in the caller's environment and the fixture
   run directly (`node --test`, outside the harness), and check which fixture can reach the real repository. Record
   the commands and result in the report.
2. Assert in `run-tests.test.mjs` that `GIT_DIR` and `GIT_WORK_TREE` are dropped.
3. Widen the test Git guard to refuse `worktree add` and a `core.bare` write whose repository is the real one; one
   owning test.
4. Make the fixtures that run Git outside the harness pass a clean environment (no inherited `GIT_*`) and an
   explicit `cwd` inside their temp tree.

## Verify

`node scripts/run-tests.mjs test/scripts/ test/git/commit-parent-death.test.mjs`, then check `git -C <main checkout>
worktree list` and `git -C <main checkout> config --get core.bare` are unchanged. Pass condition: criterion 6.

## Rollback

Revert the phase's merge commit.
