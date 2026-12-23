# Phase 8: parallel test runs on fg-server

**Conclusion: `CARGO_SLOTS` stays 3.** Four copies at once finished 30.0 runs per hour against 29.3 for three in the
undisturbed repeats, 2 % more, where the rule asks for 10 % in both repeats. Each run then took 2.5 times as long as
alone (the limit is 1.5), and in one of the two repeats two of the four copies were red. No code changes.

## What was measured

- Script: `reports/parallel-test-runs.sh` at `b6b94d7fd5` (branch `free-agent-slots-per-machine/p08`), order 1, 2, 3, 4,
  4, 3, 2, 1, on 2026-12-23 from 23:18 to 00:11, from the lead's session, which has no memory limit of its own.
- One copy: `cargo test --offline --no-fail-fast -p fgos-coding -p fgos-supervision -p fgos-run-supervisor -p fgos-config
  -p fgos-identity`, with a new, empty build folder each time and 24 / N compile jobs.
- Why these crates: together they take about 190 s cold on their own (the brief asks for 3 to 6 minutes), 3 GiB of disk
  a copy, and they are green in the lead's sandbox. `fgos-workflow` was left out because its worktree-binding tests are
  red there.
- Raw `cargo` was measured, not the `full-suite` queue, which would hold a fourth copy back.

## Results

| N | repeat | jobs | slowest wall (s) | runs/hr | slowdown | copy CPU (s) | machine CPU (s) | other CPU % | io % | cpu % | mem % | max target (GiB) | min free (GiB) | exit | disturbed |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| 1 | 1 | 24 | 195.11 | 18.5 | 1.03 | 401.7 | 797.2 | 49.6 | 13.68 | 1.11 | 0.09 | 2.993 | 30.8 | 0 | other_cpu_above_20pct |
| 1 | 2 | 24 | 184.54 | 19.5 | 0.97 | 416.8 | 649.1 | 35.8 | 19.86 | 1.04 | 0.02 | 2.993 | 30.9 | 0 | other_cpu_above_20pct |
| 2 | 1 | 12 | 290.19 | 24.8 | 1.53 | 891.9 | 1411.2 | 36.8 | 38.44 | 1.45 | 0.70 | 2.993 | 27.8 | 0,0 | other_cpu_above_20pct |
| 2 | 2 | 12 | 297.63 | 24.2 | 1.57 | 870.3 | 1145.0 | 24.0 | 38.21 | 1.20 | 0.73 | 2.993 | 27.9 | 0,0 | other_cpu_above_20pct |
| 3 | 1 | 8 | 392.70 | 27.5 | 2.07 | 1420.5 | 2135.8 | 33.5 | 47.99 | 2.56 | 2.29 | 2.993 | 24.8 | 0,0,0 | other_cpu_above_20pct |
| 3 | 2 | 8 | 369.11 | 29.3 | 1.94 | 1421.2 | 1758.0 | 19.2 | 51.15 | 5.52 | 0.27 | 2.993 | 24.8 | 0,0,0 | no |
| 4 | 1 | 6 | 505.22 | - | - | 1919.3 | 2680.2 | 28.4 | 56.59 | 2.74 | 0.83 | 2.993 | 21.8 | 0,0,101,101 | other_cpu_above_20pct |
| 4 | 2 | 6 | 480.39 | 30.0 | 2.53 | 1847.7 | 2273.6 | 18.7 | 61.08 | 2.34 | 0.30 | 2.993 | 21.8 | 0,0,0,0 | no |

"Slowdown" is the slowest copy against the mean of the two N = 1 repeats. "io %", "cpu %" and "mem %" are the share of
the window in which some task was stalled on that resource.

## How far the numbers hold

- Every level was measured twice; none was left out for disk.
- Six of the eight repeats are marked disturbed: other processes used more than 20 % of the CPU time spent. The machine
  carried other agent sessions the whole time. The two undisturbed repeats are the second ones of N = 3 and N = 4, the
  pair the rule compares. Both N = 1 repeats are disturbed, so the slowdown column has a disturbed baseline; a quieter
  baseline would be faster and make the slowdowns larger, not smaller.
- The first N = 4 repeat has no runs per hour because two copies failed in `fgos-run-supervisor --test all`. The script
  keeps only the tail of a copy's log, so the name of the red test is not known. The same tests were green in the 18
  other copies. Load is the likely cause, not a proven one.
- Copies start cold and together. Real runs start apart and often warm, so they lean on the disk less.

## What it says about the machine

The disk is what the copies wait for, not the CPU: with three copies some task was stalled on io for about half of the
time, and on CPU for 3 to 6 %. The third copy still pays: 28.4 runs per hour on average against 24.5 for two, 16 % more,
though that comparison includes disturbed repeats. This fits the plan's choice to move the machine's level on disk
pressure.
