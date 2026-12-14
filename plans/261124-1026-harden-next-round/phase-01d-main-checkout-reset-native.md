# Phase 1d: main-checkout-reset native

Layer: T2–T3 session (git). Size: 0.5 agent session(s). Depends on: 1c. Wave 5.

Retires: route `main-checkout-reset`; Node 170 lines.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t2t3-t8.md §4 C
- src/runner/main-checkout-reset-guard.mjs
- packages/git/rust/src/restore.rs (SafeRestore)

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `apps/fgos/src/wiring/main_checkout_reset.rs`
- `apps/fgos/src/wiring/mod.rs`
- `apps/fgos/src/main.rs`
- `apps/fgos/tests/main_checkout_reset.rs`
- `src/runner/main-checkout-reset-guard.mjs`
- `test/runner/main-checkout-reset-guard.test.mjs`
- `src/cli/command-registry.mjs`
- `bin/fgos.mjs`
- `test/architecture.test.mjs`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-1d.md`
- `packages/host-runtime/contracts/command-routes.json`
- `packages/host-runtime/contracts/command-manifest.json`

## Steps

1. Port every rule of the Node use case to `apps/fgos/src/wiring/main_checkout_reset.rs` over SafeRestore, each with its own test: dirty tree, lost commits, `--confirm`; refused from a linked-worktree cwd without `--dir` (`main-checkout-reset-guard.mjs:104-115`); SafeRestore runs under the main-checkout lock and refuses while a land holds it (`:16`, `:104`). One CLI wiring test.
2. Make `main-checkout-reset` a native route (`node scripts/export-command-selectors.mjs`); drop its `bin/fgos.mjs` case and import; delete the Node module and test; remove the `test/architecture.test.mjs` entry and baseline lines.
3. Add one `changelog.d/261214-2000-harden-<phase>.md` fragment.

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos main_checkout_reset`
- `cargo test -p fgos-git --test safe_restore`
- run-one `test/rust-host/command-routes.test.mjs test/cli/fgos-lock-fence.test.mjs test/architecture.test.mjs`

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
