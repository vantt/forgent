# Phase 4: src/git refuses under a hot lock through one door

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-bf524ylx3o`.

## Inputs

- `plan.md` Outcome 4, criterion 5; the row (Done when).
- `rg -n 'hotLockDepth\(\) > 0' src/git` at `8ef0d8e597`: `worktree`, `refs`, `scoped-commit`, `sync`, `restore`,
  `inspect`, `index`, `remote`, `recovery`, `land` (`.mjs`), each with its own message, four with no code.
- The door: `holderLock.hotExecRefusal` (native door version 4, `src/native/door.mjs:32`), rule in
  `packages/holder-lock/rust/src/hot_record.rs`.
- Test `test/git/inspect.test.mjs:65` already asserts `exec-under-hot-lock` for one port.
- The Node payload is shrinking (legacy-node): if a module retires first, note its commit.

## Files it may write

The ten `src/git/*.mjs` modules above, `test/git/inspect.test.mjs`, and its report. No new Node file.

## Steps

1. Each module refuses through `holderLock.hotExecRefusal` (one code, one message source); delete each hand copy.
2. Extend `test/git/inspect.test.mjs` with one wiring proof that a second module's refusal carries the door's code
   and message; the hot-lock contract test stays as it is.

## Verify

`node --test test/git/ test/state/`; `rg -n 'hotLockDepth\(\) > 0' src/git` is empty. Pass condition: criterion 5.

## Rollback

Revert the phase's merge commit.
