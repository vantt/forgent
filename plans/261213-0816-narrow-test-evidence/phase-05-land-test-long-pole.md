# Phase 5: Land test long pole

Bring `packages/supervision/rust/tests/land.rs` (164 tests, 651 s alone on 2026-12-11) under 300 s without dropping
an assertion. Plan: [plan.md](plan.md), criterion 9.

## Inputs

- `packages/supervision/rust/tests/land.rs` (5828 lines): its sleeps (lines 817, 1458 a 600 s helper child, 1494,
  4442, 4525, 4631, 4814), `std::env::set_var` (line 5059), `two_concurrent_lands_into_one_target_serialize`
  (line 1821), the `SHIM` `OnceLock` (line 1983), and how each test builds its bare remote and clone.
- `packages/supervision/rust/src/land.rs` (read only; owned by sibling `261213-0816-land-and-run-fail-early-visible`):
  the timeouts and lock waits a test can shorten through existing seams (config values, injected clocks).
- `~/.cache/clean-verify-261211/cargo.log` (the 651 s line), `plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-3-tests.md`
  "Unresolved" (serialization not checked).

## Footprint

`packages/supervision/rust/tests/land.rs` and new `packages/supervision/rust/tests/land_*.rs` files only. Not the
crate's `Cargo.toml` (phase 7) and not `src/` (sibling plan).

## Steps

1. Rebase on `origin/main`. Measure at the start: wall of `cargo test -p fgos-supervision --test land` (after one
   warm build), and per test: list with `-- --list`, then time each with `-- --exact <name>` (a loop; record the 15
   slowest). Note the load average.
2. Classify the long tests: a wait that runs to its full timeout (a sleep or poll that could end on the condition),
   a lock shared across tests that serializes them, a heavy fixture rebuilt per test.
3. Fix each long pole inside the test file: end waits on the condition with a bounded poll, give tests that share a
   lock their own lock root, pass shorter timeouts through the seams the source already exposes, build a shared
   read-only fixture once (`OnceLock`, like `SHIM`). No assertion removed or loosened; a test that proves a timeout
   keeps proving it with a shorter configured value.
4. If the profile shows the binary is bounded by tests that must stay serial (the `set_var` test, the concurrency
   test), move those into a `land_serial.rs` target and the rest into themed `land_*.rs` files only when that lets the
   remaining tests run in parallel; otherwise keep one file. Same test names, same count.
5. Measure again the same way; write before/after (wall, 15 slowest, load) into the unit result for the phase 8
   report.

## Verify

```sh
cargo test -p fgos-supervision --test land 2>&1 | tail -3
cargo test -p fgos-supervision -- --list 2>/dev/null | grep -c ': test$'
cargo clippy -p fgos-supervision --all-targets -- -D warnings
```

Pass: green; the land tests' total wall at most 300 s with load under the core count; the crate's test count equals
its count at the base; clippy clean.

## Rollback

Revert the phase's merge; only test files change.
