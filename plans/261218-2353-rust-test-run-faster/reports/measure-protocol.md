# Measure protocol: the Rust test compile (phase 1, p-rqwepjefce)

Owner of the numbers: the lead of plan `261218-2353-rust-test-run-faster` until the plan is `done`, then the runner
area owner. Every later phase of this plan that claims a saving re-runs this protocol and appends its rows here.

## 1. The protocol

What is run, from the plan's worktree, with its own `CARGO_TARGET_DIR` (never a shared one: the checkout's
`.cargo/config.toml` points `target-dir` at the main checkout's `.fgos/runtime/seat/cargo-target`, so a measurement
without the env var would write into the main checkout's cache):

| arm | command | what it is for |
|---|---|---|
| `ws` | `cargo test --workspace --no-run --timings` | the full gate compile (criteria 2, 6; phases 4, 6) |
| `four` | `cargo test -p fgos-supervision -p fgos-workflow -p fgos-execution-engine -p fgos-run-supervisor --no-run --timings` | phase 3's before/after (criterion 5) |

Rules:

1. Environment: `CARGO_INCREMENTAL` unset (the gate's default: incremental on for workspace crates), the dev profile
   of the root `Cargo.toml` as it stands. A phase 4 arm changes only the env it tests.
2. Warm-up: one unmeasured run of the arm first (a fresh target dir, and the `four` arm unifies features differently
   from `ws`, so its first run compiles third-party crates again: `four` rep 1 below is that warm-up).
3. Dirtying, identical before every repeat: `touch packages/process/rust/src/lib.rs` (fgos-process is the 677 s case:
   nearly every workspace crate and every test binary depends on it).
4. Queue and load: a repeat starts only when `fgos lock-status` shows `full-suite` free and the 1-minute load is at
   most 4 (poll every 30 s). The repeat does not hold the queue: no shell door takes the `full-suite` lock around an
   arbitrary command (the Node door `scripts/lib/full-suite-queue.mjs` needs the addon, which the activated channel
   does not ship: `lock-driver-unavailable: git-addon-unavailable`), and `fgos coding test run` cannot pass
   `--no-run` to cargo. So the protocol checks the queue is free instead of holding it.
5. Three measured repeats per arm; the median is the number.
6. Recorded per repeat: wall (`/usr/bin/time %e`), CPU-s = user+sys of the cargo child tree (`/usr/bin/time %U %S`,
   the same `getrusage(RUSAGE_CHILDREN)` figure the run line now records as `cargoCpuSeconds`), machine CPU-s
   (`/proc/stat` user+nice+system delta, a cross-check), the load average at start and end, the `--timings` HTML
   (critical path and per-unit seconds), and bytes written to the disk (`/sys/block/nvme0n1/stat` sectors-written
   delta; the window has no `sync`, so writeback can spill past the end: read it as approximate).

The driver used (kept here because scratch is deleted; run it from the worktree root):

```sh
# measure.sh <label> <reps> <cargo args...>
unset CARGO_INCREMENTAL
i=1
while [ "$i" -le "$reps" ]; do
  until [ "$(fgos lock-status | grep -A5 '"name": "full-suite"' | grep -c '"status": "free"')" = 1 ] \
        && awk -v l="$(cut -d' ' -f1 /proc/loadavg)" 'BEGIN{exit !(l<=4)}'; do sleep 30; done
  start_load=$(cat /proc/loadavg)
  touch packages/process/rust/src/lib.rs
  cpu0=$(awk '/^cpu /{print $2+$3+$4}' /proc/stat)
  /usr/bin/time -f "%e %U %S" -o "$label-$i.time" cargo test "$@" --no-run --timings >"$label-$i.log" 2>&1
  cpu1=$(awk '/^cpu /{print $2+$3+$4}' /proc/stat)
  cp "$CARGO_TARGET_DIR/cargo-timings/cargo-timing.html" "$label-$i.html"
  echo "$label $i $(cat "$label-$i.time") machine=$(( (cpu1-cpu0)/$(getconf CLK_TCK) )) start=[$start_load] end=[$(cat /proc/loadavg)]"
  i=$((i+1))
done
```

Critical path from the HTML: walk back from the last unit to finish, each step to the blocker
(`unblocked_units` / `unblocked_rmeta_units` of `UNIT_DATA`) that released it last.

## 2. Baseline (2026-12-19, base 248dedbb78 + the phase 1 change; 24 cores, 30 GB RAM, Samsung SSD 980 500 GB at 81 % full)

Machine quiet at start (load 1.6 at 04:47, no other agent's rustc; every rustc seen during the runs was this one's).

### `ws`: `cargo test --workspace --no-run`, fgos-process touched

| rep | start (+07) | wall s | CPU-s (user+sys) | machine CPU-s | load 1m start / end | disk written |
|---|---|---|---|---|---|---|
| 1 | 05:04:06 | 525.5 | 289.1 | 401 | 3.23 / 58.3 | not sampled |
| 2 | 05:16:02 | 542.4 | 307.2 | 437 | 3.48 / 61.3 | not fully sampled |
| 3 | 05:28:15 | 559.4 | 303.2 | 433 | 3.80 / 55.3 | 18.8 GB (5.2 GB read) |
| **median** | | **542.4** | **303.2** | 433 | | |

All three exit 0; 174 units rebuilt each time (27 workspace crates compiled, 138 test units). The test executables of
one build total about 17.9 GB (mean 89 MB), which is what the build writes.

Critical path (identical shape in all three): fgos-process -> ... -> fgos-execution (rmeta) -> **fgos-execution-engine
lib** -> **`fgos` bin (test)**.

| unit | rep 1 | rep 2 | rep 3 | median s |
|---|---|---|---|---|
| fgos-execution-engine (lib, on the path) | 305 | 330 | 369 | 330 |
| `fgos` bin (test) (on the path, last) | 204 | 200 | 165 | 200 |
| `fgos` bin | 205 | 193 | 160 | 193 |
| fgos-execution (lib) | 216 | 224 | 139 | 216 |
| fgos-execution-engine lib (test) | 228 | 236 | 164 | 228 |
| fgos-execution lib (test) | 137 | 166 | 198 | 166 |
| fgos-observe (lib) | 124 | 174 | 149 | 149 |
| fgos-node-addon | 243 | 256 | 226 | 243 |
| fgos-coding lib (test) | 190 | 196 | 257 | 196 |
| sum of all unit seconds | 8333 | 9256 | 9310 | 9256 |
| of which test-target units | 6511 | 7228 | 7399 | 7228 |

Test-unit seconds of phase 3's crates inside `ws` (median of 3): supervision 488 (6 units), workflow 759 (9),
execution-engine 1027 (7), run-supervisor 674 (12).

### `four`: the four phase 3 crates, fgos-process touched

| rep | start (+07) | wall s | CPU-s (user+sys) | machine CPU-s | load 1m start / end | disk written |
|---|---|---|---|---|---|---|
| 1 (warm-up: third-party crates recompiled for this feature set) | 05:41:10 | 89.5 | 190.5 | 213 | 3.00 / 14.0 | 3.8 GB |
| 2 | 05:45:14 | 74.8 | 73.7 | 91 | 3.74 / 21.8 | 2.3 GB |
| 3 | 05:49:35 | 42.8 | 74.6 | 86 | 2.83 / 17.2 | 1.3 GB |
| 4 | 05:53:29 | 44.5 | 76.9 | 84 | 2.63 / 19.3 | n/a |
| **median (2-4)** | | **44.5** | **74.6** | 86 | | |

53 units, 34 of them test units. Test-unit seconds (median of reps 2-4): supervision 6, workflow 32,
execution-engine 80, run-supervisor 13.

## 3. What the numbers say (read before phases 3-6)

1. **The workspace compile is bound by disk writes, not CPU.** 542 s wall for 303 CPU-s on 24 cores: about 0.6 cores
   busy on average. During a `ws` repeat `vmstat` shows 100 to 200 processes in uninterruptible wait, 97-99 % iowait and
   about 30-35 MB/s written; `/proc/pressure/io` reached full avg10 93 %. The 1-minute load of 55-160 during a repeat
   is this I/O wait, not CPU demand (and not other agents).
2. **"Unit seconds" are not CPU-s.** The plan's evidence base calls the timings sum (10838, test units 8412) CPU-s; the
   real CPU-s of the same build shape is about 300. The same units take 13x to 80x longer inside `ws` than inside
   `four` (execution-engine test units 1027 vs 80 s; supervision 488 vs 6 s) with the same code, because 138 links
   write about 18 GB at once. A unit's timings duration measures how long it waited for the disk.
3. Consequences for later phases:
   - Phase 3 (criterion 5): CPU-s of `four` (74.6) is the agreed gate, but the saving that matters is fewer bytes
     linked: every test binary statically links its whole dependency closure, so one merged binary instead of N
     writes roughly (N-1) closures less. Record the written GB and the `ws` wall too, not CPU-s alone.
   - Phase 4: `debug = "line-tables-only"` on workspace crates (test binaries 368 -> 169 MB in the one-crate
     experiment) and `CARGO_INCREMENTAL=0` (target dir -43 %, no incremental cache writes) attack the bytes, so their
     wall effect should be larger than their CPU effect. Measure wall and written GB per arm.
   - Phase 5: the path is engine lib (~330 s) then the `fgos` bin test (~200 s); both are long here mostly because
     they wait for the disk while every test binary links. Measure them on `four`-style narrow builds as well as `ws`.
   - Phase 6: the `fgos` bin (193 s) and its test unit (200 s) are both on or next to the path; their size is the
     lever, same reading as above.
4. These numbers are this machine on 2026-12-19 (SSD 81 % full, swap full at 7.6 GB). A machine with a faster or
   emptier disk will show a smaller wall and the same CPU-s; compare a phase's before and after only on the same
   machine, same day if possible.

## 4. The run line

`fgos coding test run` now writes `cargoCpuSeconds` (user+sys of the cargo child tree, the `getrusage(RUSAGE_CHILDREN)`
delta around the spawn; null where the platform has no reader) beside `cargoSeconds` on every line of
`.fgos/runtime/test-affected-runs.jsonl`. The reader is `fgos_process::facts::children_cpu_seconds`. It reaches plain
`fgos` with the next activated release.
