# Phase 3: release check memory measure (2026-12-14)

Measured on this machine (24 cores, 31.4 GiB RAM), worktree `fix/nte-js`, through `scripts/run-tests.mjs`
(memory-capped systemd scope, `release.gate.memoryPercent` 60), with the phase 3 code.

## Node

Set: 98 of the 293 files `node scripts/test-affected.mjs` selects to run for a change to
`packages/process/rust/src/lib.rs` (a recent Rust-touching path; every third file of the list, against the live map
of `e9340eeb96`), run at the old fixed value: `node scripts/run-tests.mjs --test-concurrency=6 <98 files>`.

| Measure | Value |
|---|---|
| Peak of the run's scope (`memory.peak`, sampled by the file watchdog every 5 s) | 5977 MiB at concurrency 6 |
| Per-slot peak | 996 MiB |
| Cap (60% of 31,433 MiB) | 18,860 MiB |
| Chosen concurrency (budget = min(cap, available)) | 18 when 18.9 GB are available; at 30 GB RAM and 60%: 18 (criterion 7 asks at least 10) |
| Wall at 6 | 352 s (959 tests, 950 pass, 1 fail, 8 skipped); load 12 to 16 at start and end |
| Wall at the derived value | not measured: the machine stayed near or above its core count (load 15 to 28) the whole session, so a wall comparison would measure the neighbours, not the concurrency |

The one red test (`test/setup/agent-wiring.test.mjs`, "init and doctor --fix write nothing in HOME outside ~/.fgos",
a `.cache/` directory appearing in HOME) failed the same way in both runs and does not touch concurrency or memory.

The first run (same set) recorded no peak: in the runner process the config door could not load the addon, so
`configuredMemoryPercent` read null and the run went **uncapped, without any scope**. Fixed in this phase: the runner
loads its staged door before it reads the cap (`loadRunnerDoor` before `configuredMemoryPercent`). Before this fix
the run's memory cap did not apply to any `run-tests.mjs` started from a checkout whose own process had no addon
loaded.

## Rust

Not measured. `node scripts/test-affected.mjs run --only rust` for this change builds and tests 23 crates in a
cold target; this unit avoids cargo by order. So the sum Node peak + Rust peak against the cap is unknown.

## Outcome

- `release.checks`: the Node check carries no `--test-concurrency`; the run sizes it (`sizeConcurrency` in
  `scripts/run-tests.mjs`) from the record `.fgos/runtime/test-run-memory.json` of the main checkout, written by
  every run whose files outnumber its slots.
- `release.parallelChecks` stays `false`: the Rust peak is not measured. With a Node peak near the cap (the derived
  concurrency fills it by design), Node plus Rust in parallel would exceed the cap whatever the Rust peak is, unless
  the Node budget is shared; that is a new behaviour, left for the owner (not planned).
