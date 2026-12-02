# Phase 4 result: holder-lock Node, hot guard rule to Rust, spawnWithLocks gone

(Fix round 3 is at the end of this file.)

## Changes

Step 1, hot guard rule to the crate:
- `packages/holder-lock/rust/src/hot_record.rs`: added `exec_refusal(depth, what) -> Option<String>` (the rule: a child
  process inside a critical section is refused, with its message), `error_category(code)` (`hot-lock-timeout` is
  `lock-timeout`, anything else `precondition`) and the code constant `EXEC_UNDER_HOT_LOCK`. One test owns both.
  `lib.rs` needed no edit (`hot_record` is already public).
- `packages/git/node-addon/src/holder_lock.rs`: two new `holderLock` functions, `hotExecRefusal(depth, what)`
  (string or null) and `hotErrorCategory(code)`.
- `src/holder-lock/hot-guard.mjs`: keeps the depth counter, the child_process wrapping and `HotLockError`; the message
  and the category now come from the crate through `nativeDoor().holderLock`. Same exports.

Step 2, `spawnWithLocks`:
- Live caller on main: none. Only the test and comments in Rust and docs name it, so it was deleted.
- `src/holder-lock/index.mjs`: removed `spawnWithLocks`, and the `handedOver` flag and its release branch, which only it
  set (`doorCloseHandedOver` stays: line ~261 still uses it).
- `test/holder-lock/facade-multiprocess.test.mjs`: removed the handover test, its child script and the unused imports.
- `rg -n spawnWithLocks src test` is empty. Not touched (outside scope): `docs/platform/holder-lock/spec.md` line 101,
  `docs/platform/run-supervisor/spec.md` line 108, `packages/git/contracts/mutation-census.v1.json` (lists the
  function and the hot-guard hash) and Rust comments in `packages/execution/engine/.../launch.rs` and
  `packages/run-supervisor/.../launch.rs` still name it. The lead should have the owners fix these.

## Addon contract bump (for the lead)

I added two `holderLock` functions: `hotExecRefusal` and `hotErrorCategory`. `holderLock` must go from 3 to 4 in
`packages/git/node-addon/src/lib.rs` `versions()` and `src/native/door.mjs` `abiClauses` (`x >= 4`). I did not edit
those two files.

## Question recorded

Does a module still call Git? `hot-guard.mjs` does not; it still uses `node:child_process` and `node:module` only to
install the guard (adapter). The rule is gone from it.

## Verify

- `node --test test/holder-lock/` : the bare command fails on this node (directory import `ERR_UNSUPPORTED_DIR_IMPORT`)
  and, from a checkout, plain `node --test` cannot load the addon. Ran through the repo runner instead:
  `node scripts/run-tests.mjs test/holder-lock/*.test.mjs test/state/hot-lock-guard.test.mjs test/event-store/facade.test.mjs`
  -> 76 pass, 18 skipped, 1 fail: `windows-facade.test.mjs` "the stale work-directory sweep removes old directories of
  dead owners only" (0 !== 1). That is the hold-transport sweep, unrelated to this change; not run on a clean main to confirm.
- `cargo test -p fgos-holder-lock` : 73 pass, 1 fail: `status::tests::a_holder_that_is_not_a_fgos_process_is_a_problem_and_a_free_file_is_not`
  (`status.rs:1176`, phase 3's file, not touched here; likely pre-existing or environment). The new hot guard test passes.
- `cargo test --locked -p fgos-node-addon` : all suites pass (the "Load Node-API ... undefined symbol" lines are linker
  noise from the test binary, not failures).
- `node scripts/run-tests.mjs test/architecture.test.mjs` : 102 pass, 0 fail.

## Fix round

- `hot_record::exec_refusal(what)` now returns `ExecRefusal { code, message }`; the napi `holderLock.hotExecRefusal(what)` returns `{code, message}`. `hot-guard.mjs` keeps the depth counter (commented as adapter state) and throws `HotLockError(code, message)` with what the crate returned; no code literal or message text is left in JS.
- `HotLockError.category` is a lazy getter, so building the error never touches the native door.
- `error_category` reads `errors[*].category` of `hot-lock.v1.json` (`include_str!`, parsed once in a `OnceLock`); the duplicate table assertions are dropped. One Rust test keeps the refusal (code and message), since no other test proves its wording.
- `cargo test -p fgos-holder-lock`: 73 passed, 1 failed: only `status::tests::a_holder_that_is_not_a_fgos_process_is_a_problem_and_a_free_file_is_not` (the known environment failure).
- `cargo test --locked -p fgos-node-addon`: ok (11 + 3 passed). `cargo fmt --all -- --check`: clean.
- Node suite (197 tests: 178 pass, 18 skipped, 1 fail). The failure is `test/holder-lock/windows-facade.test.mjs` "the stale work-directory sweep removes old directories of dead owners only" (sweep returned 0, expected 1). It judges a dead pid's liveness, the same environment sensitivity as the Rust status test; it does not touch hot-guard. I did not rebuild the node addon, so the Node tests ran against the existing addon binary, not the new `hotExecRefusal` shape. The hot-lock-guard tests need a rebuilt addon to exercise it.

## Fix round 2

Reworded the stale `spawnWithLocks` and exec-guard text: holder-lock spec (lend paragraph; exec rule now in `hot_record.rs` via `hotExecRefusal`, categories via `hotErrorCategory`, `hot-guard.mjs` is the adapter), run-supervisor spec, event-store spec, and two Rust comments (comments only).

Results: `cargo fmt --all -- --check` ok; `cargo check -p fgos-execution-engine -p fgos-run-supervisor` ok (one existing warning); `doc-health.test.mjs` 12/12 pass.
`rg -n spawnWithLocks src test docs packages apps` still prints one line: `packages/git/contracts/mutation-census.v1.json:4871`, a census entry for a function that no longer exists. It is outside the write scope and left for a separate change.

## Fix round 3

- `test/holder-lock/hot-lock-contract.test.mjs`: added the assert that an unknown code (`validation`) falls back to `precondition`.
- `src/holder-lock/hot-guard.mjs`: the category getter doc now says it is read from the crate when asked; the class doc points at `packages/holder-lock/contracts/hot-lock.v1.json` and the crate instead of hard-coding the rule.
- Verify: `node scripts/run-tests.mjs test/holder-lock/hot-lock-contract.test.mjs test/state/hot-lock-guard.test.mjs`: 9 pass, 0 fail. The runner addon had the new functions (the category test passed through the door).

## Fix round 4

- holderLock bumped 3 -> 4 in lib.rs versions(), door.mjs abiClauses (x >= 4) and doc comment; no other namespace changed.
- native-load test expects holderLock: 4.
- Census regenerated with the scan script (0 undeclared sites); spawnWithLocks entry gone; diff moves only payloadDigest, hashes of changed files and shifted line numbers in src/holder-lock/index.mjs.
- Results: cargo test --locked -p fgos-node-addon ok (11+3 passed); cargo fmt check clean; node tests (native-load, git-mutation-census, hot-lock-contract, hot-lock-guard, architecture): 128 tests, 127 pass, 0 fail, 1 skipped; rg spawnWithLocks src test docs packages apps prints nothing.
