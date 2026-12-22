# Phase 6: Test runs record agents and pressure

Each test run says how busy the machine was while it ran, and hands cargo runs to the machine's standard runs.
Criterion 7, and the data behind criterion 9. Decisions D1, D6.

## Inputs

- `domains/coding/rust/src/test/run.rs`: the metrics line (`cargoCpuSeconds`, `cargoLoad1m`) and `RunPorts`.
- `facts::machine_pressure()` and its mean helper (phase 2); `machine_capacity.rs` (phase 1): counting held seats and
  appending a standard run.
- `DISCUSSION.md` section 3, "Ba phép đo": one line per run, nothing per process.

## Files this phase may write

`domains/coding/rust/Cargo.toml`, `Cargo.lock`, `domains/coding/rust/src/test/run.rs`,
`domains/coding/rust/tests/test_run.rs`, `changelog.d/261222-1321-test-runs-record-pressure.md`.

## Steps

1. Depend on `fgos-run-supervisor` with `default-features = false`; the pack links no supervisor code.
2. Read the pressure totals before the first child and after the last one; record the mean percent of disk, memory and
   CPU as `pressure`, each null when unknown. Take a separate reading around the cargo child for step 4.
3. Record `agents`: seats held at the start and at the end, null when the pool cannot be read. A run in a sandbox may see
   no pool; that is null, never 0.
4. After a cargo run that exited 0 and was not served by the compile cache, append `{seconds, cpuSeconds, diskPressure,
   agents}` to the machine's standard runs. A failed append is ignored: recording never fails a test run.
5. Take the facts through `RunPorts`, as the clock and children already are, so the test needs no real pressure. Add
   the changelog fragment.

## Tests

In `tests/test_run.rs`, extend the test that reads the metrics line: known pressure and seats give the expected mean and
counts; unknown ones give null; a red or cached cargo run appends no standard run.

## Verify

```bash
cargo test -p fgos-coding test_run
fgos coding authority check --diff <branch point>
fgos coding test run --base <branch point>
```

Pass: all green. A run of the working-tree build (`npm run fgos:dev -- coding test run --base <branch point>`) writes a
last line in `.fgos/runtime/test-affected-runs.jsonl` that carries `pressure` and `agents`.

## Rollback

Revert the phase commit; readers ignore unknown fields of older lines.
