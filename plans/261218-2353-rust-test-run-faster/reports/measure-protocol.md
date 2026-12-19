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

## 5. Phase 3: merged test binaries (`four` arm, 2026-12-19)

Same arm and dirtying as section 1, run from worktree `mb13` with its own target dir. Deviation: a repeat started at
1-minute load at most 6 (not 4), because two other agents were building; rep 1 of each set is the warm-up. Extra
columns: `test bins` is the count and total size of the test executables the arm builds (read from
`cargo test --no-run --message-format=json`), `written` the `/sys/block/nvme0n1/stat` sectors-written delta.

| set | rep | start | wall s | CPU-s (user+sys) | machine CPU-s | written | test bins | load 1m start / end |
|---|---|---|---|---|---|---|---|---|
| before | 2 | 07:07:31 | 106.0 | 65.1 | 201 | 3.6 GB | 34, 5247 MB | 5.7 / 49.7 |
| before | 3 | 07:12:50 | 78.1 | 67.6 | 81 | 2.8 GB | 34, 5247 MB | 5.6 / 49.0 |
| before | 4 | 07:17:10 | 82.2 | 73.9 | 88 | 2.9 GB | 34, 5247 MB | 5.5 / 85.0 |
| after | 2 | 07:23:09 | 22.0 | 38.6 | 42 | 0.8 GB | 19, 2885 MB | 5.1 / 8.1 |
| after | 3 | 07:24:32 | 25.2 | 42.7 | 49 | 0.9 GB | 19, 2885 MB | 4.7 / 7.6 |
| after | 4 | 07:25:58 | 22.2 | 40.6 | 44 | 0.8 GB | 19, 2885 MB | 5.1 / 7.4 |
| before (2nd set) | 2-4 | 07:35-07:48 | 227 / 180 / 251 | 85.1 / 84.4 / 90.1 | 173 / 139 / 199 | 8.2 / 6.4 / 8.5 GB | 34, 5247 MB | 4.5-5.8 / 62-95 |
| after (2nd set) | 2-4 | 08:00-08:02 | 20.8 / 25.8 / 27.6 | 38.6 / 37.4 / 38.7 | 41 / 42 / 44 | 0.7 / 0.9 / 1.0 GB | 19, 2885 MB | 5.7-5.8 / 5.8-10 |

Medians (first sets): wall 82.2 -> 22.2 s, CPU-s 67.6 -> 40.6 (-40 %), test executables 5247 -> 2885 MB (-45 %),
written about 2.9 -> 0.8 GB. The second before-set overlapped another agent's workspace build (sp13, end load 62-95)
and is kept only to show the direction holds under contention; the first sets are the numbers. Phase 1's baseline
(44.5 s, 74.6 CPU-s) was taken on a quieter machine; the CPU-s figure is the comparable one, and it falls below it.
The `ws` arm was not re-run (an 18 GB build on a shared disk): its expected effect is 15 fewer test links, about
2.4 GB less written of the about 17.9 GB per rebuild, to be confirmed by phase 4's `ws` runs.

## 6. Phase 4: the gate-only compile environment (`ws` arm, 2026-12-19, base 3d6ae1289a)

Same `ws` arm and dirtying as section 1 (`touch packages/process/rust/src/lib.rs`, `cargo test --workspace --no-run`),
run from worktree `ge13`, all arms in ONE target dir so that each arm's artifacts sit beside the others, as they would
in a target dir a dev and the gate share. Arms (each changes only the env named; `CARGO_INCREMENTAL` otherwise unset):

| arm | env | what it changes |
|---|---|---|
| A | none | today's gate |
| B | `CARGO_INCREMENTAL=0` | no incremental cache for workspace crates |
| C | `CARGO_INCREMENTAL=0` + `CARGO_PROFILE_DEV_DEBUG=line-tables-only` | B plus line tables only for workspace crates |
| D | `CARGO_PROFILE_DEV_DEBUG=line-tables-only` | line tables only for workspace crates, incremental kept |
| E | `CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=unpacked` | full debug info, split into `.dwo` files (coordinator's request after phase 5) |

Deviations: a repeat started at 1-minute load below 6, and from 12:44 after at most 300 s of waiting (another agent's
back-to-back workspace builds in `~/.cache/fg-exp2` kept the load above 6; E 2 started at load 114 during the tail of
one). Columns: CPU-s = user+sys of the cargo tree; `written` = `/sys/block/nvme0n1/stat` delta (the whole disk);
`out` = total bytes of the files the repeat wrote in the target dir (own bytes, immune to other builds; sampled from
E 0 on); `units` = packages cargo printed `Compiling` for.

| arm rep | start | wall s | CPU-s | written GB | out GB | units | load 1m start / end | note |
|---|---|---|---|---|---|---|---|---|
| A 0 | 09:20 | 813.5 | 840.4 | 27.4 | | 266 | 5.6 / 40.5 | cold warm-up |
| B 0 (A to B, no touch) | 09:39 | 509.2 | 482.2 | 16.3 | | 46 | 5.1 / 227.8 | first switch: every workspace crate, dir 25.2 -> 42.3 GB |
| A 1 | 09:51 | 563.6 | 271.1 | 18.8 | | 27 | 5.9 / 55.0 | discounted: phase 5 builds in the same seconds |
| B 1 | 10:04 | 527.3 | 387.6 | 17.4 | | 27 | 5.5 / 101.7 | |
| A 2 | 10:16 | 514.2 | 261.5 | 18.4 | | 27 | 5.9 / 46.3 | discounted: phase 5 builds in the same seconds |
| B 2 | 10:27 | 542.8 | 452.9 | 16.9 | | 27 | 5.9 / 256.6 | |
| A 3 | 10:40 | 469.2 | 262.5 | 15.9 | | 27 | 4.7 / 65.0 | |
| B 3 | 10:51 | 441.9 | 428.1 | 14.3 | | 27 | 5.5 / 155.5 | |
| C 0 (switch) | 11:03 | 184.7 | 388.5 | 6.4 | | 44 | 4.9 / 123.1 | first switch, dir +9.2 GB |
| C 1 | 11:09 | 206.0 | 313.3 | 7.2 | | 27 | 5.7 / 141.7 | |
| A 4 | 11:17 | 569.1 | 275.9 | 17.8 | | 27 | 5.1 / 60.3 | |
| C 2 | 11:30 | 174.9 | 329.1 | 5.4 | | 27 | 5.3 / 136.6 | |
| E 0 (switch) | 11:36 | 335.7 | 687.8 | 11.6 | 16.8 | 266 | 5.5 / 37.7 | first switch rebuilds EVERY unit, third-party too; dir +14.6 GB |
| D 0 (switch) | 11:42 | n/a | 501.3 | n/a | | 44 | | first switch; wall includes waiting on E 0's build lock |
| E 1 | 11:53 | 266.4 | 163.7 | 8.9 | 10.9 | 27 | 4.7 / 15.5 | |
| A 6 | 11:59 | 1371.6 | 273.2 | 41.8 | 21.5 | 27 | 5.8 / 38.8 | wall and written include another agent's workspace build |
| E 2 | 12:48 | 224.1 | 159.9 | 7.0 | 10.9 | 27 | 113.9 / 35.4 | started in another build's tail |
| D 1 | 12:55 | 212.5 | 167.2 | 7.4 | 12.1 | 27 | 4.6 / 48.1 | |
| A 7 | 13:01 | 419.1 | 251.8 | 16.0 | 21.5 | 27 | 5.2 / 37.1 | |
| E 3 | 13:11 | 183.1 | 166.2 | 7.0 | 11.0 | 27 | 5.4 / 30.2 | |
| D 2 | 13:16 | 196.9 | 160.2 | 7.1 | 12.1 | 27 | 5.8 / 39.0 | |
| D 3 | 13:22 | 160.0 | 167.0 | 7.0 | 12.1 | 27 | 4.7 / 33.5 | |

Medians (A of the clean A 3, A 4, A 7; C of two repeats):

| arm | wall s | CPU-s | written GB | out GB | test executables | vs A |
|---|---|---|---|---|---|---|
| A | 469.2 | 262.5 | 16.0 | 21.5 | 186, 15.1 GB | |
| B | 527.3 | 428.1 | 16.9 | | | CPU +63 % |
| C | 190 | 321 | 6.3 | | 186, 7.9 GB | CPU +22 %, written -61 % |
| **D** | **196.9** | **167.0** | **7.1** | **12.1** | **184-186, 7.7 GB** | **CPU -36 %, written -56 %, wall -58 %** |
| E | 224.1 | 163.7 | 7.0 | 10.9 | 186, 6.7 GB (+ `.dwo`) | CPU -38 %, written -56 % |

Against phase 1's baseline (303 CPU-s, 542 s, 18.8 GB) arm A now reads 262.5 CPU-s, 469 s, 16.0 GB: phase 3's 15
fewer test links show as about 2.8 GB less written per rebuild (section 5 expected 2.4 GB).

Alternation (step 2). Every one of these env values changes cargo's metadata hash, so an arm's artifacts get new file
names and live beside the other arm's in the same target dir. The first build of a new arm in a dir compiles every
workspace crate again (B, C, D: 44-46 path packages, 390-500 CPU-s) or, for E, every unit including third-party
crates (266, 688 CPU-s), and adds the arm's set to the dir (B +17 GB, C +9 GB, E +15 GB). After that, switching costs
nothing: with A and D both present, D after A rebuilt 1 package in 3.0 s and A after D 1 package in 2.4 s (the node
addon, which rebuilds on every call in every arm). A source change is compiled once per set that builds it (A after a
D repeat recompiled the same 27 packages a touched A repeat does: 262.9 CPU-s).

Panic text (step 3): no test reads `RUST_BACKTRACE` or matches backtrace text (`rg 'RUST_BACKTRACE|backtrace'` over
`*.rs`: no hit). A scratch crate panicking on an index prints the same `at ./src/main.rs:1:30` frame with no setting,
with `line-tables-only` and with `split-debuginfo=unpacked`.

Verdict: adopt D on the gate's cargo child through the spawn port (`CARGO_GATE_ENV` in `run.rs`), drop B, C and E.
- B is dropped: the touch dirtying leaves a dependency's metadata byte-identical, which incremental reuses well, and
  without it every rebuilt crate compiles from nothing: +63 % CPU-s, no fewer bytes.
- C is dropped: D minus incremental, and dearer than D on CPU-s.
- D and E are equal on CPU-s and bytes written (within the repeat spread). D wins on the switch: its first build in
  a shared dir recompiles only workspace crates (dependencies already build with line tables only from
  `[profile.dev.package."*"]`), where E recompiles every unit including third-party crates; and D is one value on every
  platform, where `split-debuginfo=unpacked` is unstable on Windows MSVC (stable rustc refuses it) and already the
  dev default on macOS, so E would need a per-OS branch. D drops variable and type info from the gate's binaries only;
  nobody debugs those, and file and line stay.
- The cache split is paid once per target dir a dev shares with the gate (about 500 CPU-s, about 12 GB more in that
  dir); the land, release and per-head targets only ever see gate builds and never pay it. Each later gate saves about
  95 CPU-s and 9 GB written (about 265 s at the disk's 34 MB/s) on a workspace rebuild, and pays for compiling again,
  with line tables only, what a dev build compiled into the other set (usually one crate's lib and tests). It is paid
  back after the first few gates.
- A workspace-wide `Cargo.toml` setting is not needed to avoid the split (switching rebuilds nothing once both sets
  exist), so no owner question. Whether developers' own builds should take D too (all builds smaller, no second set) is
  a separate choice about their debugging; named as a follow-up idea in the phase 4 closing note.

## 7. Phase 8: a bounded job count per build (`ws` arm, 2026-12-19, base ddf03a9763)

Same `ws` arm and dirtying as section 1, run from worktree `cb13` with its own target dir and the gate env of section 6
(`CARGO_PROFILE_DEV_DEBUG=line-tables-only`, `CARGO_INCREMENTAL` unset). The two arms differ only in
`CARGO_BUILD_JOBS`: `before` is cargo's default (24 jobs on this machine, today's gate), `after` is 8 (the machine's
24 cores divided by the queue's 3 build slots, what the gate now passes). A repeat started at 1-minute load below 6
or after at most 300 s of waiting; every repeat waited 150-300 s, mostly for the load of the previous repeat to
decay. No other `rustc` ran at any start (`pgrep -c rustc` = 0). Rep 0 was a cold warm-up (266 units, 350 s,
646 CPU-s, 13.1 GB written). Columns as in section 6; `written` is the `/proc/diskstats` delta of the whole disk.

### Single build, interleaved

| arm rep | start | wall s | CPU-s | machine CPU-s | written GB | load 1m start / end |
|---|---|---|---|---|---|---|
| before 1 | 14:54 | 262.0 | 161.3 | 261 | 8.4 | 7.5 / 46.5 |
| after 1 | 15:01 | 200.8 | 145.0 | 197 | 7.0 | 5.0 / 34.0 |
| before 2 | 15:07 | 209.5 | 155.0 | 202 | 7.2 | 5.3 / 63.2 |
| after 2 | 15:14 | 194.7 | 154.1 | 197 | 7.1 | 5.0 / 27.6 |
| before 3 | 15:19 | 206.7 | 152.0 | 196 | 7.1 | 4.8 / 57.9 |
| after 3 | 15:26 | 214.7 | 142.4 | 191 | 7.5 | 5.7 / 23.6 |
| **median before / after** | | **209.5 / 200.8** | **155.0 / 145.0** | | 7.2 / 7.1 | end 57.9 / 27.6 |

Alone on the machine, 8 jobs build the workspace as fast as 24 (wall -4 %, inside the repeat spread; CPU-s -6 %),
and the build's own load falls by half: the build is bound by disk writes (section 3), so more parallel `rustc` and
link jobs only queue on the disk.

### Two builds at once, interleaved (the contention the cap is for)

The `ws` build in its target dir and, started the same second after the same touch, the narrow arm of
`critical-path.md` (`cargo test -p fgos-execution -p fgos-execution-engine --no-run`) in a second, warmed target dir
(2.3 GB, deleted after the four pairs). Both builds take the arm's `CARGO_BUILD_JOBS`.

| arm rep | start | `ws` wall s / CPU-s | narrow wall s / CPU-s | machine CPU-s | load 1m start / at narrow end / end |
|---|---|---|---|---|---|
| before 1 | 15:33 | 252.3 / 160.4 | 93.2 / 17.1 | 241 | 5.2 / 90.5 / 62.4 |
| after 1 | 15:40 | 224.7 / 150.0 | 16.4 / 15.1 | 224 | 5.0 / 10.0 / 37.2 |
| before 2 | 15:46 | 261.0 / 161.0 | 233.8 / 17.5 | 238 | 5.7 / 62.0 / 44.6 |
| after 2 | 15:54 | 233.5 / 146.5 | 18.7 / 15.9 | 237 | 5.2 / 7.8 / 25.9 |

With 24 jobs each, the small build beside a workspace build took 93 and 234 s for about 17 CPU-s (its quiet wall is
about 15 s, `critical-path.md` section 1); with 8 jobs each it took 16 and 19 s, and the workspace build itself was
about 11 % faster (252 / 261 -> 225 / 233 s). Mechanism read from the numbers, not traced in the kernel: 24 parallel
jobs of one build fill the disk's write queue and every other build's writes wait behind them; 8 leave room.

Slot wait: these runs called plain `cargo`, not the queue, so no repeat waited for a seat. The wait is on the run
line (`cargoSlotWaitSeconds`) from the next activated release; the queue's own test proves the seat count and the
fail-open wait. Not measured: other slot and job splits (2 slots of 12 jobs), and more than three builds at once
(two workspace target dirs at once would not fit the disk's free space).

Verdict: adopt. Wall improves under contention (criterion 2), and does not get worse for a build alone.
