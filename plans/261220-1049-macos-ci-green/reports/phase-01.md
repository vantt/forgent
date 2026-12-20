# Phase 1 report: macOS `npm test`

## What was wrong

CI run 50569004876 (`cross-os (macos-latest)`) ended with `# fail 2`:

1. `fgos-shell-integration` no-install case: a Homebrew `PATH` problem, already fixed on main (ec189162b8).
2. `test/cli/fgos-workflow-propose.test.mjs` "the proposal writes nothing...": the dispatch lines enter on a milestone
   (`decisions-locked`) that the first dispatch settles only when its confined worker runs. macOS has no confinement
   backend yet (gap `confinement`, row p-gl243nld2h), so the `validate` line was refused with `entry-milestone-unmet`.
   The case had been skipped under `git-wal`; lifting that gap exposed this one. Not a production bug.

The "left-by-a-killed-file*: 1" line is not an outer-suite failure and not a macOS or `/var` vs `/private/var` matter:
the `runSelectedTests ... removes it with whatever a killed file left in it` case in `test/scripts/run-tests.test.mjs`
runs an inner runner that deliberately plants that directory, and the inner runner logs the ERROR. The same line
appears in Linux shard 1. The outer run's exit status came only from the 2 failures above.

## Fix

The propose case now runs its parser, worktree and start lines on every platform and runs the confined dispatch lines
only where `macosGap('confinement')` is closed (it records a diagnostic on macOS). Nothing else was touched.

## Proof

Commit 4b07fa1b3d. CI run 50581445309 (head df6e132b16, contains it): job `cross-os (macos-latest)` (156096390694),
step `npm test` concluded success. Locally the touched test file and `test/helpers/macos-gaps.test.mjs` pass on Linux.
