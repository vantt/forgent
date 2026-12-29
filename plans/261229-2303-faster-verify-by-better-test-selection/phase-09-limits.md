# Phase 9: machine limits and sccache per check

Capability: `code:implement`. Implements D9, D13, D18, P17. Criteria 12 (ceiling, numbers), 15 (setting) and 16.

## Inputs

- The keys of phase 2. The seats and compile cache of `run.rs`, `scripts/lib/full-suite-queue.mjs`.

## Files

As in the phase table.

## Steps

1. Test seats: kernel locks `test-seat-<k>` beside `full-suite`, as many as `testsAtOnce`. One order everywhere: suite seat,
   compile seat, test seats. Adapters that compile do so first; test seats are taken after it and freed before the next
   adapter.
2. A run takes free seats up to its `parallel`, by default three quarters of the ceiling. With none free it waits, names who
   holds them in the ticket's progress, and has no limit of its own: a holder that ends or dies frees its seats.
3. A run inside another takes no seats and uses the number its parent handed down in the environment. The queue switch `off`
   still works.
4. A sandboxed run that cannot open the seats runs two tests at once and says so. `npm test` takes its seats through
   `full-suite-queue.mjs`.
5. Hand the number on: Node `--test-concurrency`, which the memory sizing may only lower; nextest `--test-threads`;
   `cargo test` as threads of one binary at a time; `{parallel}` for a declared adapter.
6. Read the numbers of section 3 row 36 from configuration, in Rust and in the Node queue door. A project value above the
   machine's is lowered, and the run says so.
7. sccache only when the check passes `--compile-cache`, the machine allows it, and it answers; else go on and print why. The
   doctor row warns when the machine allows it, a check asks for it and it is missing.

## Verification

`cargo test -p fgos-coding --test all limits`, `cargo test -p fgos-coding --test all compile_cache_`,
`node --test test/scripts/full-suite-queue.test.mjs test/scripts/run-tests.test.mjs`, then `fgos coding test run --base <plan branch>`. Pass: green with more than
zero tests; real processes prove the ceiling with two runs, a nested run under a ceiling of 1, and a killed holder.

## Rollback

Revert the phase merge, later phases first.
