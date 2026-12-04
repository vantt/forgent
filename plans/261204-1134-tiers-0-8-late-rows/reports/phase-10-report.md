# Phase 10 report: test helpers die with their parent and catch a stale prefer

## Changed

- `test/helpers/hold-lock-in-child.mjs`: the child is spawned with a stdin pipe the parent keeps open; the child exits on stdin `end`/`error`, so a dead parent ends it (replaces the bare `setInterval`).
- `test/event-store/background-seal.test.mjs`: new test "a lock-holder child exits within a bound once its parent is killed". A parent process holds a lock via `holdLockInChild`, is SIGKILLed, and the child must be gone (ESRCH) within 5 s.
- `test/helpers/workflow-runner-fixture.mjs`: new `assertPreferNamesRegisteredExecutors(runner)`, called in `useDistinctFamilies` before `writeProjectConfig`. It checks every `prefer` pool in `runner.capabilities`, `roles` and `personas` against `runner.executors` and fails naming the entry (`runner.<table>.<key>.prefer names executor "<x>"`).
- `test/helpers/config-fixture.test.mjs`: new test for that check (accepts registered pools; refuses a stale capability and a stale persona entry by name).

## Verify

Bare `node --test` cannot load the native addon (`git-addon-unavailable`), so the staged runner was used:

`node scripts/run-tests.mjs test/event-store/background-seal.test.mjs test/helpers/config-fixture.test.mjs`

Result: tests 15, pass 15, fail 0 (exit 0), including both new tests.

## Notes

- `useDistinctFamilies` overwrites every `prefer` pool itself, so the guard is a backstop for later edits to that function, and its proof is a direct unit test of the helper.
