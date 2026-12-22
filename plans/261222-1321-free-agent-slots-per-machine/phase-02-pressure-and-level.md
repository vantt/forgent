# Phase 2: Pressure facts, the level policy and the capacity files

`process` reads how hard the machine is waiting; `supervision` turns it into the next level; `run-supervisor` gets the files both are kept in. No
wiring. Criteria 2, 5 and 9. Decisions D1, D2, D6.

## Inputs

- `DISCUSSION.md` section 6 ("Chỉnh L") and the table of zones in section 3; where they differ, section 6 wins,
  except the lowest level: `plan.md` "Owner amendments".
- `packages/process/rust/src/facts.rs` (`memory_available_bytes`, `load_average_1m`: the shape of a fact whose absence
  means "unknown") and `platform/linux.rs`.
- `packages/component-authority/model/doors/process-facts-proc.yaml`: the allowed count of `/proc` matches per file.

- `packages/run-supervisor/rust/src/assignment_layout.rs`: the example of a module outside the `supervise` feature.

## Files this phase may write

`packages/process/rust/src/facts.rs`, `packages/process/rust/src/platform/linux.rs`,
`packages/component-authority/model/doors/process-facts-proc.yaml`, `docs/platform/process/spec.md`,
`packages/supervision/rust/src/machine_level.rs`, `packages/supervision/rust/src/lib.rs`,
`packages/supervision/rust/tests/machine_level.rs`, `packages/supervision/rust/tests/all.rs`,
`packages/run-supervisor/rust/src/{machine_capacity,lib}.rs`,
`packages/run-supervisor/rust/tests/{machine_capacity,all}.rs`, `packages/holder-lock/rust/src/port.rs`,
`packages/holder-lock/rust/tests/multiprocess.rs`.

## Steps

1. Add `facts::machine_pressure()`: for disk, memory and CPU each an `Option` of `{avg300, total_us}` from the `some` line
   of `/proc/pressure/{io,memory,cpu}`. `None` off Linux, when the kernel has it off, or when a line does not parse.
   Add a helper that turns two `total_us` readings and the time between them into a mean percent.
2. Add `facts::hardware()`: cores, CPU model, total memory, and the model and size of the disk holding a given path; each
   part optional. Raise the count in the door file to the new number of matches.
3. In `machine_level.rs` write `next_level(input) -> LevelDecision`, pure. Input: the current level and when it last
   changed, the start level, now, disk pressure `avg300` as an `Option`, seats held, whether the level refused a fresh
   waiter (never one refused by the order alone), and the thresholds. Rules: first, a current level below the start level is
   lifted to it at once (the owner raised `workerSlots.ceiling`); unknown pressure gives "unknown" and changes nothing, never treated as 0; no
   level yet gives the start level; less than 10 minutes (a constant) since the last change keeps it; below `low` with a refused
   waiter gives L + 1; from `low` up to `high` keeps it; from `high` up gives 3/4 of the seats held, rounded down, at
   least the start level, and never above the current L.
4. Write `learn_thresholds(runs, configured) -> Thresholds`, pure. The standard job is the largest group of runs whose CPU
   seconds lie within a factor of 1.45 of each other (the spread of the discussion's 39 runs). With fewer than 30 such
   runs, or fewer than 5 of them below 20 % pressure, answer the configured thresholds. The idle time is the median of
   the runs below 20 %. `high` is the lowest multiple of 5 from 20 to 80 at which the median run at or above it is
   slower than 1.5 times the idle time; none found keeps the configured one. `low` stays 15 points below `high`.
5. Add `machine_capacity.rs`, outside the `supervise` feature so the coding pack can link it with
   `default-features = false`. It is the only reader and writer of `<stateRoot>/capacity/`: `level.json`
   (`{level, changedAt, measuredAt, unreadableSince}`, epoch seconds, the last one empty while pressure can be read), `samples.jsonl` (about two days), `hardware.json`,
   `runs.jsonl` (seconds, CPU seconds, mean pressures, agents, whether the run counts as standard). It also names the two seat
   pools (`lane`, `head-seat`), counts their held seats, and owns the project inbox `<main>/.fgos/runtime/capacity/inbox/`: `drop_run` writes one new file per run,
   `collect_runs` takes at most 200 regular files of at most 16 KiB each, opened without following a link or blocking and
   typed on the open handle; checks every number's range, appends the good ones to `runs.jsonl` and deletes the files it
   read. Anything else (a link, a pipe, a directory) is skipped, does not count toward the 200, and is reported once. Every function takes its
   roots as arguments. A missing or unreadable level is "no level", never level 0.
6. `probe` opens the lock file read-write, which fails in a sandbox where the state root is read-only: on Unix fall back
   to a read-only open. Windows is unchanged.
7. Document both facts in the process spec.

## Tests

- `machine_level.rs`: each zone and its two edges (exactly 30, exactly 45); the 10-minute limit up and down; the floor
  at the start level; a drop never raises L; unknown pressure changes nothing; no waiter means no raise; a raised start
  level lifts the current one at once.
- `learn_thresholds`: 29 runs keep the configured pair; 39 synthetic runs built from the discussion's table (medians 714,
  793, 890, 1221 s) move `high` to the point where the median passes 1.5 times the idle time.
- `machine_capacity.rs`: a good inbox file is collected once; a link, a pipe, an oversized file and out-of-range numbers
  are dropped; 200 directories do not stop a good file from being collected; a missing level is "no level".
- `packages/holder-lock/rust/tests/multiprocess.rs`: a probe of a read-only lock file answers held and free.
- `platform/linux.rs`: parses a recorded pressure text; a malformed text is `None`.

## Verify

```bash
cargo test -p fgos-process facts
cargo test -p fgos-process linux
cargo test -p fgos-supervision machine_level
cargo test -p fgos-run-supervisor machine_capacity
cargo test -p fgos-holder-lock probe
fgos coding authority check --diff <branch point>
fgos coding test run --base <branch point>
```

Pass: all green.

## Rollback

Revert the phase commit; nothing calls these functions before phases 1, 4 and 7.
