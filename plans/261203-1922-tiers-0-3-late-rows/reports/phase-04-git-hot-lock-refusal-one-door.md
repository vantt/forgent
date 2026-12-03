# Phase 4 report: src/git refuses under a hot lock through one door

Status: DONE_WITH_CONCERNS

## Done

- `src/git/inspect.mjs` now exports `refuseUnderHotLock(what)`. It reads `holderLock.hotExecRefusal(what)` (the crate's code and message) and throws `HotLockError` with them, so the code and message have one source.
- `worktree`, `refs`, `scoped-commit`, `sync`, `restore`, `index`, `remote`, `recovery`, `land` (`.mjs`) and the Inspect port itself call it. All ten hand-written `hotLockDepth() > 0` refusals are deleted. Four of them used to throw with no code.
- `test/git/inspect.test.mjs`: one new wiring proof. A `createGitRefs` refusal under a hot lock carries exactly the door's code and message. The existing Inspect contract assertion is unchanged.

## Verify

- `node --test test/git/inspect.test.mjs`: pass, 0 fail.
- `rg -n 'hotLockDepth\(\) > 0' src/git` still shows `src/git/config.mjs:5`, which is outside the write scope. It has the same hand copy (`Git RepositoryConfig`). See needsWrites.
- The broad `test/git` and `test/state` run has failures. The ones I opened (`test/state/cleanup-harness.test.mjs`) test merge ancestry and do not touch the hot lock, so they look unrelated. I did not compare against a clean baseline.
- One failure is caused by this change: `test/git/native-load.test.mjs:169` matches `/exec-under-hot-lock/` against the message. The door's message is "Git publication was called inside a hot-lock critical section…", with no code text. Fix that line to `{ code: 'exec-under-hot-lock' }`, as lines 168 and 202 already do.

## needsWrites

- `src/git/config.mjs`: replace its hand copy with `refuseUnderHotLock('Git RepositoryConfig')` imported from `./inspect.mjs`.
- `test/git/native-load.test.mjs:169`: assert `{ code: 'exec-under-hot-lock' }`.

## Review fixes

- `src/git/config.mjs` now refuses through the door (`failIfInside('Git RepositoryConfig')`); no hand-copied refusal text remains.
- `test/git/native-load.test.mjs` asserts `{ code: 'exec-under-hot-lock' }` for `createGitPublication` under a hot lock instead of matching message text.
- One door: `failIfInside` in `src/holder-lock/hot-guard.mjs` is exported (name kept; it describes what it does). All eleven `src/git` modules call it; `refuseUnderHotLock` is deleted from `inspect.mjs` and transport modules no longer import `inspect.mjs`. No new Node file; baseline unchanged (350 lines).
- `rg 'hotLockDepth\(\) > 0' src/git` finds nothing.

## Verification

- `node --test test/git/*.test.mjs`: 156 pass, 6 fail. All six are `git-addon-not-shipped` environment failures (3 in e2e-consumer-noncoding, 3 in one-door).
- `test/holder-lock/*.test.mjs`: 38 pass, 10 fail; `test/state/*.test.mjs`: 1091 pass, 122 fail. Failures carry `git-addon-not-shipped`, `process-door-not-shipped`, `host-missing`, `lock-driver-unavailable`, `EROFS`, plus hot-lock-multiprocess waits that need the process door; none is a hot-lock refusal assertion. I did not run base for an exact diff.
