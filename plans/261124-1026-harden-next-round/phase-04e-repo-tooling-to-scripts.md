# Phase 4e: Repo tooling moves to scripts/lib

Layer: T9 repo tooling. Size: 1 agent session(s). Depends on: 1f, 4d. Wave 14.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t9.md §4 T9-5, §7, §8 Q5
- src/setup/{skill-wrappers,instruction-projections,outside-labels,release-targets,release-binary-path,git-hooks}.mjs
- src/session-host/start-context.mjs

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `src/setup/instruction-projections.mjs`
- `src/setup/outside-labels.mjs`
- `src/setup/release-targets.mjs`
- `src/setup/release-binary-path.mjs`
- `src/setup/git-hooks.mjs`
- `src/session-host/start-context.mjs`
- `scripts/lib/`
- `scripts/install-git-hooks.mjs`
- `scripts/project-agents.mjs`
- `scripts/write-test-marker.mjs`
- `package.json`
- `test/setup/`
- `test/scripts/`
- `test/rust-host/release-targets.test.mjs`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `src/setup/registrations.mjs`

## Steps

1. Move `instruction-projections`, `outside-labels`, `release-targets`, `release-binary-path` to `scripts/lib/` and `git-hooks` to `scripts/install-git-hooks.mjs` (sets `core.hooksPath` with a census-declared `git config`, D-R14); delete the dead re-export of `mainCheckoutHookWired` in `src/setup/registrations.mjs:50` (the row is native, `wiring/doctor/git.rs:633`). `skill-wrappers.mjs` stays: `registrations.mjs:31` imports it; it moves in 5p. Moved modules keep importing `src/util/refuse-symlink.mjs` (no copy; 5o moves it).
2. Replace `composeStart` with the Rust start-context through the host; delete `start-context.mjs` (its head callers went in 1f).
3. Give `scripts/write-test-marker.mjs` its own argv read; update `package.json` scripts and every importing test.
4. `npm run build:skills` must produce no diff (the AGENTS.md block and the projection ledger regenerate byte-identically).

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `npm run build:skills && git diff --exit-code`
- run-one `test/setup/skill-wrappers.test.mjs test/setup/instruction-projections.test.mjs test/scripts/release-packaging.test.mjs test/rust-host/release-targets.test.mjs`
- `npm test`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
