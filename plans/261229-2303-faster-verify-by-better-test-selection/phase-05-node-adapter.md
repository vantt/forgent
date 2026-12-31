# Phase 5: Node adapter with inputs and JUnit

Capability: `code:implement`. Implements P2, P10, D20 and row p-tvljgdrmqy. Criterion 14 and the Node part of 1 and 4.

## Inputs

- The contract of phase 2. `scripts/run-tests.mjs` (reporter, guards, exit codes 1 and 2), the recorder. Audit A6, A7.

## Files

As in the phase table.

## Steps

1. The runner's own reporter writes JUnit from `test:pass` and `test:fail` events to the path in `FGOS_TEST_JUNIT_TO`, with
   the file as suite. A parent that fails after a green child and a failing suite hook are failures there.
2. It still writes the failed-files list and the exit codes the active release reads.
3. A guard red, a killed runner or a file that stopped halfway is a failure without a name, never cleared by a rerun.
4. The adapter reads JUnit. For a tree whose runner writes none, it reads the failed-files list, so a branch cut earlier is
   still judged. A red known only by its file is a red
   without names, since another test of that file may be red at the branch point. Neither one: also red without names.
5. Every run records inputs. Measure the cost on 40 files, three runs each way, in `reports/node-recording.md`.
6. Listings: a listed directory reaches a test when a name below it is added, removed or renamed. A `git` child whose working
   directory is in the checkout lists everything below it. A directory handed to any child counts with its content.
7. The current import graph stays as a second source. Failing names are matched by file and full name.

## Verification

`node --test test/scripts/run-tests.test.mjs test/scripts/test-dep-recorder.test.mjs`,
`cargo test -p fgos-coding --test all node_adapter`, then `fgos coding test run --base <plan branch>`. Pass: green, and that last run proves the active release
still reads the new runner.

## Rollback

Revert the phase merge, later phases first.
