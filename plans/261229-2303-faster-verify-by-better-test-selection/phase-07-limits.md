# Phase 7: machine limits and sccache per check

Capability: `code:implement`. Implements D9, D13, D18, P17. Criteria 12 (ceiling, numbers) and 16.

## Inputs

- The config keys of phase 1. `run.rs` (seats, `compile_cache`), `scripts/lib/full-suite-queue.mjs`.

## Files

`domains/coding/rust/src/test/**`, `domains/coding/rust/tests/limits.rs`, the lock registry, `full-suite-queue.mjs` and its
test, `packaging.rs`.

## Steps

1. Test seats: `test-seat-<k>` kernel locks beside `full-suite`, as many as `verify.machine.testsAtOnce`. A run takes free
   seats up to its `parallel` (default: half the ceiling, at least 1), waits only when none is free, and hands the number
   it got to the adapter. A dead holder frees its seats.
2. Each adapter passes that number on: Node `--test-concurrency` (the memory sizing may only lower it), nextest
   `--test-threads`, `cargo test` one binary at a time with that many threads, the declared adapter as `{parallel}`.
3. Read the numbers of section 3 row 36 from configuration in Rust and in the Node queue door. A project value above the
   machine's is lowered to it, and the run says so.
4. sccache: used when the check passes `--compile-cache`, the machine allows it (`verify.compileCache`, default now
   `sccache`), and it answers. Otherwise the run goes on and prints the reason. The size limit is `compileCacheGb`.
5. The doctor row reads the new meaning: it warns when a check asks for sccache and the machine has none.

## Verification

`cargo test -p fgos-coding --test all limits_` and `compile_cache_`,
`node --test test/scripts/full-suite-queue.test.mjs`, then `fgos coding test run --base <plan branch>`. Pass: green; two
real processes asking for the whole ceiling never hold more than it together.

## Rollback

Revert the phase merge.
