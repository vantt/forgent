# Phase 3: Release check concurrency from memory

Replace the release recipe's fixed `--test-concurrency=6` with a concurrency the Node test run derives from measured
memory, and run the Node and Rust checks side by side only when measured memory allows. Plan: [plan.md](plan.md),
criteria 5 and 7.

## Inputs

- `.fgos/config.yaml` `release:` block (`checks`, the `--test-concurrency=6` at line 461; `parallelChecks` absent so
  `false` from `core/config-standard/release.yaml:10`; `gate.memoryPercent` 60 by default) and the `supervisorScope`
  `@fgos:why` (a full gate peaked at 12 GB and was OOM-killed on 2026-12-02).
- `scripts/run-tests.mjs`: `configuredMemoryPercent`, `userScopeRunner`, `cappedRunCommand` (the run's transient
  systemd scope, `MemoryMax=<percent>%`), the watchdog that already polls each run (`startFileWatchdog`), and how
  forwarded `--test-concurrency` reaches `node --test`.
- `scripts/test-proof-inventory.mjs` `LAST_RUN_PATH` (`.fgos/runtime/test-suite-last-run.json`: wall, CPU, per-file
  CPU of the last full run) and `scripts/test-timing.mjs` (`maxRssKb` from GNU time), as existing places a memory
  measure can live.
- `plans/reports/review-261211-2125-release-run-duration.md` (serial chain; Node uses 6 of 24 cores).
- `packages/session-host/rust/src/release.rs` `run_checks` (how `parallelChecks` runs the recipe; read only).
- Owning proof file: `test/scripts/run-tests.test.mjs`.

## Footprint

`scripts/run-tests.mjs`, `scripts/test-proof-inventory.mjs`, `test/scripts/run-tests.test.mjs`, `.fgos/config.yaml`
(only `release.checks` and `release.parallelChecks`), `docs/platform/run-supervisor/spec.md` (one decision-history
line). Not the full-suite queue (`scripts/lib/full-suite-queue.mjs`, sibling `261213-0816-stop-self-congestion`).

## Steps

1. Rebase on `origin/main` (phase 1 may have touched `scripts/run-tests.mjs`).
2. Measure: the run records its peak memory and the concurrency it ran at in the existing last-run record (sampled
   from the run's own systemd scope `memory.current`/`memory.peak` by the watchdog that already polls, or from the
   existing GNU-time measure if that fits better; reuse, do not add a second sampler). No scope reachable: nothing is
   recorded and the old default applies.
3. Size: when no `--test-concurrency` is forwarded, the run picks
   `min(availableParallelism - 1, floor(budget / perSlotPeak))`, at least 1, where `budget` is the smaller of
   `memoryPercent` of total RAM and `MemAvailable` at start, and `perSlotPeak` is the last recorded peak divided by its
   concurrency (no record: the current default). An explicit `--test-concurrency` still wins. Print the chosen value
   and its inputs on the run's existing summary output.
4. Owning proof in `test/scripts/run-tests.test.mjs`: concurrency derives from a recorded peak, the cap and available
   memory through seams (no real memory read in the test), an explicit flag wins, no record keeps the default.
5. Measure once on this machine, through the full-suite queue, with load under the core count: the selected Node set
   of a recent Rust-touching commit at the derived concurrency (peak, wall), and `node scripts/test-affected.mjs run
   --only rust` for the same commit (peak from its scope or `/usr/bin/time -v`). Write
   `reports/phase-03-release-memory.md` in the plan dir: Node peak, Rust peak, cap, chosen concurrency, wall at 6 vs
   derived.
6. Recipe: drop `--`, `--test-concurrency=6` from the Node check in `release.checks`, with an `@fgos:why` naming the
   measure. Set `release.parallelChecks: true` only if Node peak plus Rust peak is at most the cap in step 5
   (`@fgos:why` with the numbers); otherwise leave it and say why in the report.
7. One dated line in `docs/platform/run-supervisor/spec.md` decision history (next to the 2026-12-11
   `FGOS_RELEASE_BASE` entry): concurrency from memory, the measured numbers, the `parallelChecks` outcome.

## Verify

```sh
node scripts/run-tests.mjs test/scripts/run-tests.test.mjs test/scripts/test-deps.test.mjs
node scripts/run-tests.mjs test/config/config-door.test.mjs
fgos config get release --json
```

Pass: tests green; the run prints the chosen concurrency and its inputs; `release.checks` has no
`--test-concurrency`; the config door reads the file.

## Rollback

Revert the phase's merge: the recipe returns to `--test-concurrency=6` and the run to Node's default; an extra field
in the last-run record is ignored by older code.
