# Phase 7: Test runs record agents and pressure

Each test run, a confined worker's included, says how busy the machine was while it ran. Criterion 7, and the data behind criterion 9. Decisions D1, D6.

## Inputs

- `domains/coding/rust/src/test/run.rs`: the metrics line (`cargoCpuSeconds`, `cargoLoad1m`) and `RunPorts`.
- `facts::machine_pressure()` and its mean helper (phase 2); `machine_capacity.rs` (phase 2): counting held seats and
  `drop_run`.
- `DISCUSSION.md` section 3, "Ba phép đo": one line per run, nothing per process.

- `packages/execution/engine/src/confinement/policy/resolver.rs` (`seat_target_resource`: the resource to copy),
  `docs/platform/agent-confinement/spec.md` section 9.5; `plan.md` "Owner amendments" 3 (the approved boundary).

## Files this phase may write

`domains/coding/rust/Cargo.toml`, `Cargo.lock`, `domains/coding/rust/src/cli.rs`, `domains/coding/rust/src/test/run.rs`,
`domains/coding/rust/tests/test_run.rs`, `packages/execution/engine/src/confinement/policy/resolver.rs`,
`packages/execution/engine/tests/confinement_policy.rs`,
`packages/execution/contracts/confinement-policy/resources.v1.json`, `docs/platform/agent-confinement/spec.md`,
`changelog.d/261222-1321-test-runs-record-pressure.md`.

## Steps

1. Add one resource beside `seat-cargo-target`: every assignment seat, read-only ones too
   (`assignment_launch_context` set and `head_key` absent; the first alone is also true for a head), gets
   `<fgosDir>/runtime/capacity/inbox` bound read-write, made as a real directory, never inside a machine-private root. A
   head session gets nothing new. Nothing else becomes writable. Update the one resolver case with an
   assignment context in `resources.v1.json` (its `ok` and `tree`). Document it in the confinement spec with its reason,
   the owner's question id and "what a worker writes here is untrusted". Say there too that the directory is shared by
   every seat, blind ones included, so it is a channel between seats (section 9.2's `hostRead: blind` does not close it).
   When the directory cannot be made real, the seat simply gets no such mount, as `seat_target_resource` does; it never
   refuses a dispatch.
2. Depend on `fgos-run-supervisor` with `default-features = false`; the pack links no supervisor code.
3. Read the pressure totals before the first child and after the last one, and around the cargo child; the mean percent
   of disk, memory and CPU is null when unknown. Read the seats held at the start and at the end; null, never 0, when
   the pool cannot be read. The metrics line carries the whole run's pressure.
4. Put `pressure` and `agents` on the metrics line, and hand every run to `drop_run`: seconds, CPU seconds, pressures,
   agents, and `standard` true only for a cargo run that exited 0 and was not served by the compile cache. A failed
   write prints one line on stderr and never fails the run. When a cargo child ran, the record's seconds, CPU seconds and
   pressure are all those of the cargo child alone: `learn_thresholds` groups runs by CPU seconds and compares their
   seconds, so Node time or a wait for a seat would skew what the machine learns. When none ran, seconds and pressure are
   the whole run's, CPU seconds is null and `standard` is false.
5. Take the facts through `RunPorts`, as the clock and children already are, so the test needs no real pressure; fill
   them in `cli.rs`. Add the changelog fragment.
6. The running host is the activated release, so this unit's own sandbox has no writable inbox yet: that is expected and
   stops nothing. The mount is proven by the policy test and, after activation, by the live proof.

## Tests

- `tests/test_run.rs`, extending the test that reads the metrics line: known pressure and seats give the expected mean and
  counts; unknown ones give null; one inbox record per run; a red or cached cargo run is not standard; a run with a Node
  part and a wait before cargo records the cargo child's seconds and pressure only; a run without cargo records its own
  seconds, null CPU seconds and is not standard.
- `tests/confinement_policy.rs`: a write seat and a read-only seat get exactly this one more read-write mount; a head
  session does not; an `.fgos` inside a machine-private root gets none; a linked `capacity` or `inbox` gives no mount and
  the launch still resolves.

## Verify

```bash
cargo test -p fgos-coding test_run
cargo test -p fgos-execution-engine confinement_policy
fgos coding authority check --diff <branch point>
fgos coding test run --base <branch point>
```

Pass: all green. A run of the working-tree build (`npm run fgos:dev -- coding test run --base <branch point>`) writes a
last line in `.fgos/runtime/test-affected-runs.jsonl` that carries `pressure` and `agents`. The lead makes that one run
outside a worker's sandbox, where the file is read-only; in the unit, `tests/test_run.rs` proves the line.

## Rollback

Revert the phase commit; readers ignore unknown fields of older lines.
