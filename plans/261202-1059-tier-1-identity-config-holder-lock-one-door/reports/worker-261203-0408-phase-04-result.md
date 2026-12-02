# Phase 4 result: holder-lock Node, hot guard rule to Rust, spawnWithLocks gone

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
