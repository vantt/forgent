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

## After: measured 2026-12-31 (row `p-6kxvo44tjb`)

**Result: criterion 5 holds. The registration mark adds no measurable time; the growth is -0.09 s, far under the 0.5 s limit.**

Measured by the secretary session on fg-server, 2026-12-31 14:57 to 14:58 +07, from the main checkout, load average 7.2 (a busy machine; the
plan asked to record the load). Two release binaries were alternated in one sitting, as the procedure above says is the stronger proof:

- without the change: release `sha256:3230752c…` (source `e8c8b220d4`), whose answer carries no `registration` (0 of 1 answers);
- with the change: release `sha256:252dd4aa…` (source `eabeadacb1`), which carries `c67b870fee` (`registration` present in the answer).

One warm-up call each (10.17 s old, 1.95 s new; the old one was a cold cache), then ten calls each in alternation, same draft as above, seconds.

| | calls | median |
|---|---|---|
| without | 1.77, 1.98, 1.89, 1.96, 1.48, 3.25, 1.69, 1.96, 1.69, 1.52 | 1.83 |
| with | 1.72, 2.35, 1.90, 1.70, 1.81, 2.51, 1.48, 1.49, 1.77, 1.43 | 1.75 |

The load was high and noisy (one outlier of 3.25 s and one of 2.51 s), so the sign of the difference means nothing; what the numbers show is that the two
sides are the same within noise. The earlier single-side median of 1.68 s (2026-12-30 20:36, load about 3) agrees.
