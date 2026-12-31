# Phase 1 step 8: locate timing

**Result: only the "before" side is measured.** Criterion 5 (`debt-ok`) is not proven yet; the comparison is open debt.

The producer's sandbox answered "This command requires approval" to running either binary directly
(`<binary> doc locate --dir <main checkout> --draft ... --json`), and the run is non-interactive. No number was taken
and no other route to the same command was used.

## What is ready for whoever measures

- Branch point: `c9ea888888380e520fb079fc076720e27b02590d`.
- Branch-point binary, built before any Rust edit (debug):
  `.fgos/runtime/tmp/branch-point-target/debug/fgos` in the phase worktree
  `261230-1740-locate-marks-registered-units-p01`. It is untracked scratch and goes with the worktree; rebuild it with
  `cargo build -p fgos --target-dir <dir>` at the branch point if it is gone.
- New binary (debug): `cargo build -p fgos` in the same worktree, then
  `../targets/261230-1740-locate-marks-registered-units-p01/debug/fgos` from the worktrees folder.
- Draft: "A linked worktree with uncommitted work must not be reclaimed while its run is alive."

## Procedure

From the worktree, with the index `ready`, one warm-up call of each, then ten calls of each in alternation:

```bash
<binary> doc locate --dir <main checkout> --draft "A linked worktree with uncommitted work must not be reclaimed while its run is alive." --json
```

Record the load, the twenty wall times and both medians here. Criterion 5 holds when the medians differ by at most 0.5 s.

## Before: the installed release, without the change

Measured by the lead on fg-server, 2026-12-30 20:36, load 2.7 to 3.2, index `ready`, from the main checkout, with the
installed `fgos` 0.2.0 (its answer carries no `registration`) and the draft above. The warm-up call took 3.44 s.

Ten calls, seconds: 1.50, 1.50, 1.51, 1.50, 1.52, 2.78, 2.47, 1.83, 2.60, 2.42. Median 1.68.

The "after" side needs a binary with the change: the two debug builds were refused to the worker, and the project hook
keeps the lead from the build directories (`p-67eeysqi6h`). Once a release that carries the change is active, the same
ten calls give it. A comparison across two sittings is weaker than the alternation planned here, so record the load.
