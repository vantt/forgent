# Phase 1b: Delete guard native

Layer: T2–T3 session. Size: 1 agent session(s). Depends on: 1a. Wave 3.

Retires: route `hook main-checkout-delete-guard` (Node path); Node 693 lines; tests → `packages/git/rust/tests/delete_guard.rs`, `apps/fgos/tests/delete_guard_hook.rs`.

## Inputs

- `plan.md` (§ Phase rules), `reports/phase-00-recount.md` (§3 one-door map, §6 decisions)
- reports/phase-00-inventory-t2t3-t8.md §4 A and (a)
- src/git/main-checkout-delete-guard.mjs
- packages/distribution/rust/src/agent_hooks.rs (prefilter)
- the `mailbox`/`questions` hook kind dispatch in apps/fgos

## Files it may write

The phase's footprint in `plan.md` (and the files `land.regenerate` rebuilds):

- `packages/git/rust/src/delete_guard.rs`
- `packages/git/rust/src/lib.rs`
- `packages/git/rust/tests/delete_guard.rs`
- `packages/git/contracts/delete-guard-vectors.v1.json`
- `apps/fgos/src/wiring/delete_guard_hook.rs`
- `apps/fgos/src/wiring/mod.rs`
- `apps/fgos/src/main.rs`
- `apps/fgos/tests/delete_guard_hook.rs`
- `src/git/main-checkout-delete-guard.mjs`
- `scripts/main-checkout-delete-guard-hook.mjs`
- `src/cli/command-registry.mjs`
- `bin/fgos.mjs`
- `test/git/main-checkout-delete-guard.test.mjs`
- `test/scripts/main-checkout-delete-guard-hook.test.mjs`
- `packages/component-authority/model/doors/delete-guard-keyword-list.yaml`
- `test/node-files-baseline.txt`
- `test/suite-baseline.json`
- `changelog.d/261214-2000-harden-1b.md`
- `packages/host-runtime/contracts/command-routes.json`
- `packages/host-runtime/contracts/command-manifest.json`
- `test/architecture.test.mjs`

## Steps

1. Record the cases of `test/git/main-checkout-delete-guard.test.mjs` as vectors into `packages/git/contracts/delete-guard-vectors.v1.json` before deleting it.
2. Port the lexer and verdict to `packages/git/rust/src/delete_guard.rs`, reusing `driver::main_checkout_root` (keep the "root has `.fgos`" rule); test it over the vectors in `packages/git/rust/tests/delete_guard.rs`.
3. Add the native hook kind `main-checkout-delete-guard` in `apps/fgos/src/wiring/delete_guard_hook.rs` beside the existing native kinds; one wiring test with rows for: Claude exit 2 + stderr, agy JSON deny, fail-open on a bad payload, Codex argv unwrap, `--cli=codex` with a zsh word-split trap, the `shell`/`shell_path`/argv[0] detection fields (`scripts/main-checkout-delete-guard-hook.mjs:32-52`), and a panic per format (Claude exit 0, agy `{"decision":"allow"}`) so the `*-hook-wired` doctor rows never see exit 1.
4. Make the kind native in `src/cli/command-registry.mjs` (`hook` native_subcommands) and run `node scripts/export-command-selectors.mjs`; drop the `bin/fgos.mjs` branch and its import (update `ARM_STATIC_IMPORTS` in `test/architecture.test.mjs`); delete the Node module, the hook script and both Node tests; remove their baseline lines.
5. Rewrite `delete-guard-keyword-list.yaml`: Node entries gone, `retiredBy` names no step (prefilter stays a lasting door).
6. Add one `changelog.d/261214-2000-harden-<phase>.md` fragment (hook runs natively; same argv).

## Verify

Pass when every command below succeeds. `run-one <test files>` = `node -e "import('./scripts/run-tests.mjs').then(m=>process.exit(m.runSelectedTests(process.argv.slice(1)).status))" <test files>` from the worktree root (`reports/phase-00-recount.md`); plain `node --test` cannot load the host and addon.

- `cargo test -p fgos-git delete_guard`
- `cargo test -p fgos --test delete_guard_hook`
- `cargo test -p fgos-distribution agent_hooks`
- run-one `test/rust-host/command-routes.test.mjs test/architecture.test.mjs`

## Outcome (2026-12-14)

- `packages/git/rust/src/delete_guard.rs` holds the lexer and verdict; `packages/git/contracts/delete-guard-vectors.v1.json`
  holds the 131 cases of the deleted Node test, cross-checked against the Node guard before deletion (131/131 equal).
  Owning proof: `packages/git/rust/tests/delete_guard.rs` (every case's verdict, its reason texts, and that every
  refusal passes the prefilter; the refusal text). Wiring proof: `apps/fgos/tests/delete_guard_hook.rs` (Claude exit 2
  and stderr, agy JSON, fail-open on a bad payload, Codex argv unwrap, `--cli=codex` traps, `shell`/`shell_path`/argv[0]);
  panic per format: unit test in `apps/fgos/src/wiring/delete_guard_hook.rs`.
- Retired: `test/git/main-checkout-delete-guard.test.mjs` (owned now by `packages/git/rust/tests/delete_guard.rs`),
  `test/scripts/main-checkout-delete-guard-hook.test.mjs` and the hook-script half of the Node guard test (owned now by
  `apps/fgos/tests/delete_guard_hook.rs`).
- Verify: `cargo test -p fgos-git delete_guard` and `--test delete_guard` pass; `cargo test -p fgos --test
  delete_guard_hook` 3/3; `cargo test -p fgos-distribution agent_hooks` 23/23; run-one `test/rust-host/command-routes.test.mjs
  test/architecture.test.mjs test/setup/agent-hooks.test.mjs` pass (one earlier run timed out the host under load 21).

Deviations:
- `driver::main_checkout_root` is reused only for a linked worktree's main checkout: it canonicalizes its start and
  trusts a worktree only through its admin back-link, while the guard must judge directories that do not exist yet
  (a `cd` into a worktree that failed to be created). The guard keeps its own disk walk to the nearest `.git` and the
  "root has `.fgos`" rule. A worktree whose back-link Git does not trust now gives no known main root (the Node guard
  parsed the gitdir text); the vector layout registers its worktree as Git does.
- An unknown kind needs the `HookKind` table in `apps/fgos/src/routing.rs` (not in the footprint); the route test
  `test/rust-host/command-routes.test.mjs` names the native kinds; `parse-cli-arguments.yaml` gains an allowed entry
  (the guard reads `rm --recursive` of a judged script, no call of its own); the packaging spec and the prefilter
  contract's note name the Rust guard instead of the Node file.
- `$HOME` of an unset environment: the Node guard expanded it to the text `undefined`; the Rust guard treats it as
  unknown.

## Rollback

Revert the phase commits on the branch. No state outside the tree changes format. Agents get the native kind only after fg-server2 activates the release; hook rows call the shim, unchanged.
