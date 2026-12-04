# Phase 10: Test helpers die with their parent and catch a stale prefer

Capability: `code:implement`. Wave 1. Rows: `p-y4jpw2klyi`, `p-pif5xjrocn`.

## Inputs

- `test/helpers/hold-lock-in-child.mjs` near 20-27 (the child loops on `setInterval` with no parent-death check);
  its users, e.g. `test/event-store/background-seal.test.mjs`.
- `test/helpers/workflow-runner-fixture.mjs` near 91-93 (`useDistinctFamilies`, `tasteServedBy`);
  `test/helpers/config-fixture.test.mjs`.

## Files it may write

`test/helpers/hold-lock-in-child.mjs`, `test/event-store/background-seal.test.mjs`,
`test/helpers/workflow-runner-fixture.mjs`, `test/helpers/config-fixture.test.mjs`, its report.

## Steps

1. The child exits when its parent dies (stdin closed or the parent pid gone). Test: kill the parent; the child is gone
   within a bound.
2. Before writing the project config, the fixture refuses a `prefer` entry that names no registered executor, naming the
   entry. Test it.

## Verify

`node --test test/event-store/background-seal.test.mjs test/helpers/config-fixture.test.mjs`. Pass condition:
criterion 10.

## Rollback

Revert the phase's merge commit.
