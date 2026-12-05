# Phase 12 fix G: loop.test.mjs:1927 discovery-sweep unclear verdict stays at `discovery`

Status: BLOCKED. No cause found, no change made.

## What I ran
- `node scripts/run-tests.mjs test/runner/loop.test.mjs` in this worktree (p12j): 94 tests, 33 pass, 61 fail.
  The 61 are every confined-worker test in the file, not only the target.
- The target alone (`--test-name-pattern="advances the item to exploring AND parks"`): fails, 'discovery' vs 'exploring',
  in 1.2 s on every run. This matches the gate's symptom but not its 8.5 s duration.
- With the test's `log` temporarily printing, the cause in this sandbox is plain:
  `discovery dispatch failed ... required confinement refused: confinement probes failed: run-output-writable
  (bwrap: No permissions to create a new namespace, likely because the kernel does not allow non-privileged user namespaces)`.
  `src/runner/loop.mjs:1450` logs that and leaves the item at `discovery`, so the stage assertion fails. The same denial fails
  the sibling clear-verdict test (`:1905`) and about 60 others.
  The debug edit was reverted; `git status` is clean.

## Why this does not explain the gate failure
In gate c-70863 only this test failed. The sibling clear-verdict test and the rest of the confined tests passed, so bwrap
worked there. This sandbox cannot run bwrap, so I cannot reproduce the gate's conditions. I did not find the gate's log
(no plan file or reachable path names c-70863-1796425789206).

## Static reading
- `src/intake/discovery.mjs:524-536`: an unclear verdict at `discovery` calls `moveStep` to `exploring`, then `putInAwaiting`.
  `parseVerdictBlock` (`src/runner/loop.mjs:645`) does no question-shape validation. I found no deterministic defect in either.
- The fixture change f0681ab4c9 dropped `configForSeats`, which restated role/persona taste. Other fixtures
  (`spawn-worker.test.mjs`, which seeds `seedFileLocalBwrapRegistry()`) still mount a confined registry; `loop.test.mjs`
  relies on the helper keying and the shipped taste. I could not test whether that matters because no confined run is possible here.
- Candidates for the gate failure, none proven: (a) a slow or failed confined dispatch under full-gate load (8.5 s vs ~1.5 s
  normal), which leaves the item at `discovery` exactly like the logged symptom; (b) a fixture taste/seat mismatch specific to
  the unclear case. The clear case passing in the same gate argues against a pure fixture error.

## Verdict
Not shown to be deterministic, not shown to be a fixture defect, not shown to be production code. Editing the fixture or src
now would be a guess. Nothing needs writing outside scope yet.

## Needed to continue
Either (1) rerun `node scripts/run-tests.mjs test/runner/loop.test.mjs` on a host where bwrap user namespaces work, several
times alone and alongside other runner files, with the test's `log` printing so the dispatch-failure message is visible; or
(2) the gate's output for c-70863-1796425789206 around this test (the `discovery dispatch failed ...` or
`produced no commit` log line). That line decides between a load-dependent confined dispatch failure and a fixture seat mismatch.
