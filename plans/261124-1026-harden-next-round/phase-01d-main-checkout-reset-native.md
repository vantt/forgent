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

## Outcome (2026-12-14)

- `apps/fgos/src/wiring/main_checkout_reset.rs` answers `fgos main-checkout-reset` natively (`git.main-checkout-reset`,
  route `native`, owner `packages/git/rust`): root door `main-checkout-only`, linked-worktree refusal without `--dir`,
  the main-checkout mutex taken once (`Wait::Try`, another holder is `lock-timeout` naming its pids), one whole-repo
  status read (`.fgos` paths are not dirt), the unconfirmed refusal with the status and the discarded commits listed,
  then SafeRestore `apply_restore` with the held handle lent. Flags, refusal texts, categories and answer fields are
  the Node verb's.
- Reused: SafeRestore, `invocation_root`, `LockScope`, the inspect port. One door: the operation-id minting moved from
  `fgos-checkout` (`git.rs`, private) to `fgos_git::wal::operation_id`, beside the `valid_id` rule it must meet; the
  checkout crate re-exports it, so no copy exists.
- Owning proof: unit tests in `main_checkout_reset.rs` (10: the six cases of the pure rule from
  `test/runner/main-checkout-reset-guard.test.mjs`, its three use-case cases, plus dirty-status listing with `.fgos`
  excluded and a held mutex). Wiring proofs: the existing `main-checkout-reset` cases of `test/cli/fgos-claim.test.mjs`,
  `test/cli/fgos-lock-fence.test.mjs` and `test/cli/fgos-disconnected-worktree-guard.test.mjs`, which now reach the
  host through `test/helpers/cli-entry.mjs`. SafeRestore: `packages/git/rust/tests/safe_restore.rs`.
- Retired: `src/runner/main-checkout-reset-guard.mjs`, `test/runner/main-checkout-reset-guard.test.mjs` (owned now by
  the unit tests above), the `bin/fgos.mjs` case and import, `lockErrorToStoreError` and the `HolderLockError` import
  (no caller left), the `main-checkout-only` argument of `mainCheckoutRootOf` (no Node caller left).

Deviations:
- No `apps/fgos/tests/main_checkout_reset.rs`: the three Node CLI files above already are the one wiring proof of the
  route (principle 8); a Rust CLI test would be a second.
- Files outside the footprint: `apps/fgos/src/cli_projector.rs` (projection arm),
  `packages/host-runtime/rust/src/catalog.rs` and `contracts/command-route-annotations.json` (the operation and route
  annotation every native verb needs), `packages/git/rust/src/wal.rs` and `packages/execution/checkout/src/git.rs`
  (id minting, above), `test/cli/fgos-lock-fence.test.mjs` (its own spawn now goes through `fgosProcess`),
  `docs/platform/git/spec.md` (caller table row), `packages/git/contracts/mutation-census.v1.json` (regenerated).
- Not updated (outside the plan footprint): `docs/explanation/main-checkout-reset-ancestor-commit-loss-guard.md` and
  `docs/knowledge/how-to-safely-git-reset-hard-the-main-checkout/safely-reset-the-main-checkout.md` still name the
  deleted Node module; follow-up for the docs owner.
- Live proof (`fgos main-checkout-reset` on the activated release) is fg-server2's.

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format.
