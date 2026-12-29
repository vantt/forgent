# Phase 3: Node adapter with inputs and JUnit

Capability: `code:implement`. Implements P2, P10, D20 and row p-tvljgdrmqy. Criterion 14 and the Node half of 1 and 4.

## Inputs

- `test/adapters/node/` from phase 1. `scripts/run-tests.mjs` (its reporter, guards and exit codes 1 and 2),
  `scripts/lib/test-dep-recorder.mjs`. Audit rows A6, A7.

## Files

`domains/coding/rust/src/test/adapters/node/**`, `domains/coding/rust/tests/node_adapter.rs`, the two scripts and their two
test files, and this phase's report file.

## Steps

1. The runner contract becomes: write JUnit to the path in `FGOS_TEST_JUNIT_TO`, inputs to `FGOS_TEST_DEP_RECORD_TO`.
   `FGOS_TEST_FAILED_FILES_TO` and its reader go, in the runner and in the adapter.
2. `run-tests.mjs` adds Node's `junit` reporter beside its own. A guard red, a killed runner or a file that stopped halfway
   is reported as a failure without a name and never cleared by a rerun (N1, N4).
3. Every run records inputs. Measure the cost on 40 files, three runs each way, in `reports/measure-node-recording.md`.
4. A listed directory reaches a test only when a name below it is added, removed or renamed, not when content changes.
   A directory handed to a child process counts with everything below it.
5. Keep the current import graph as the second source of reach. A test file no list knows is always chosen.
6. Failing names are matched by file and full name, so `files_declaring` and the name patterns take the identity.

## Verification

`node --test test/scripts/run-tests.test.mjs test/scripts/test-dep-recorder.test.mjs`,
`cargo test -p fgos-coding --test all node_adapter_`, then `fgos coding test run --base <plan branch>`. Pass: green.

## Rollback

Revert the phase merge.
