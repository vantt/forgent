# Critical path report: fgos-execution and fgos-execution-engine (phase 5, criterion 7)

Measured 2026-12-19 (+07) in worktree `cp13` (origin/main 3d6ae1289a, phase 3 merged), own target dir,
`CARGO_INCREMENTAL=0` (deviation from the protocol's unset; the effect is per unit and the same in every arm here).
Driver: the protocol of `measure-protocol.md` section 1 on a narrow arm, plus a `RUSTC_WRAPPER` that records each
rustc unit's own wall and CPU-s (user+sys, `/usr/bin/time`, threads and the linker child included). That per-unit
CPU-s is the real CPU a unit burns; the `--timings` duration is not (measure-protocol section 3).

Arm `narrow`: `cargo test -p fgos-execution -p fgos-execution-engine --no-run --timings`, `touch
packages/process/rust/src/lib.rs` before each repeat (21 units rebuilt). A repeat started at 1-minute load below 6 with
no workspace build running; phases 4 and 6 were measuring workspace builds in the same hours, so two repeats
overlapped one of theirs (marked "contended").

## 1. Where the time goes

### Quiet versus contended, same build, same code

| repeat | start | load 1m start / end | wall s | CPU-s (cargo tree) | execution lib wall / CPU-s | engine lib wall / CPU-s | last test binary wall / CPU-s |
|---|---|---|---|---|---|---|---|
| base 2 (quiet) | 10:04 | 5.77 / 5.49 | **15.3** | 57.4 | 2.6 / 4.3 | 4.1 / 6.5 | 2.6 / 4.6 |
| testfalse 1 (quiet, arm of section 2) | 11:09 | 5.85 / 6.41 | 14.9 | 50.4 | 2.6 / 4.2 | 4.1 / 6.1 | 1.9 / 4.8 |
| testfalse 2 (quiet) | 11:09 | 5.97 / 7.47 | 16.9 | 56.8 | 2.6 / 4.5 | 4.5 / 7.1 | 4.0 / 7.2 |
| base 3 (contended: phase 4 `ws` started the same second) | 10:16 | 5.94 / 174 | **238.8** | 72.8 | 43.6 / 5.0 | 100.7 / 7.0 | 123 / 3.0-5.4 |

Quiet critical path (base 2, from the timings HTML): fgos-process 0.6 s, holder-lock 0.7, git 3.9, identity 1.0, config
0.9, observe 2.6, run-result 0.3, **fgos-execution lib 2.6, fgos-execution-engine lib 4.1**, engine `all` test 2.6:
15.3 s end to end. The engine lib starts on the execution rmeta (pipelined); a test or bin target that depends on the
engine waits for the whole engine rlib.

The two crates' own work on the path is about 7 s wall and 11 CPU-s. With another build on the disk, the same units
take 15x to 50x longer at the same CPU-s.

### Inside the engine lib unit (one `cargo rustc -- -Ztime-passes -Zmacro-stats`, load 50 rising to 150-197)

| pass | wall s |
|---|---|
| parse + macro expansion | 2.9 |
| type check + borrow check | 1.8 |
| monomorphization, codegen to LLVM IR, LLVM, finish | 5.7 |
| **generate_crate_metadata** (encode and write the 5 MB rmeta) | **53.6** |
| **link_rlib** (write the 66 MB rlib) | **62.4** |
| total | 124.0 |

116 of 124 s are the unit writing its two output files while the disk was saturated. The compiler's own passes
are about 10 s even then.

### The same units inside the workspace gate (phase 4's `A` repeats, protocol env, trunk after phase 3)

| repeat | `ws` wall s | written GB | execution lib s | engine lib s (start, duration) | `fgos` bin (test) s |
|---|---|---|---|---|---|
| A-1 | 563.6 | 18.8 | 246 | 17, 252 | 281 |
| A-2 | 514.2 | 18.4 | 249 | 11, 289 | 210 |
| A-3 | 469.2 | 15.9 | 147 | 9, 244 | 214 |

The path is unchanged from phase 1: fgos-observe → fgos-execution → **fgos-execution-engine lib** → **`fgos` bin
(test)**. The engine lib starts 9-17 s into the build and finishes at 253-300 s; the `fgos` bin test starts the moment
it finishes. Its intrinsic cost is 4 s wall. `ws` wall divided by bytes written is 33-36 MB/s in all three repeats:
**the workspace gate's wall is its bytes written divided by about 34 MB/s on this disk.**

Mechanism (read from the numbers, not traced in the kernel): the narrow arm writes about 1.4 GB, which fits in the page
cache's dirty allowance (`vm.dirty_ratio` 20 % of about 25 GB available), so its writes return at once. The workspace
build writes 16-19 GB, mostly test executables linked by 130+ test units at the same time; past the dirty limit every
writer is throttled to the disk's rate, the critical-path units included. The disk is 89-90 % full and swap is full,
which is why the rate is 34 MB/s on an NVMe drive.

## 2. Candidates, measured

Bytes are the size of the files the arm produces (test executables, rlibs); the `written` column of the driver is not
used here because it has no `sync` and mixes in other agents' writeback.

| candidate | measured (narrow arm) | effect on the `ws` path | cost | verdict |
|---|---|---|---|---|
| **A. Fewer bytes per workspace rebuild: `split-debuginfo = "unpacked"`** (env `CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=unpacked`; debug info stays in per-crate `.dwo` files and is not copied into every test executable) | test executables 1414 MB → **519 MB (-63 %)** (all 159→55, all 212→90, lib tests 136→43 and 162→59, unit_run 196→74, transport_round 188→71, confinement_cleanup 187→70, settlement 174→57); rlibs engine 66→57, execution 50→43 MB; `.dwo` written once per crate (165 MB, deps included). Quiet wall 16.8 / 15.2 s, CPU-s 51.6 / 53.8 (vs 57.4) | if the same ratio holds workspace-wide, about 10 GB less of 16-19 GB, about 300 s of the ~500 s `ws` wall at 34 MB/s. Not measured on `ws` | one profile line or one env on the gate's spawn; to verify: a panic backtrace still names file and line, and a debugger still finds the `.dwo` files beside the objects | **go, for phase 4 to decide** (its criterion 6 is the gate compile env); no new row |
| **B. Remaining separate engine binaries join `tests/all.rs`** (settlement, transport_round, unit_run call `set_var`) | they are 196 + 188 + 174 = 558 MB of test executables per rebuild; each link costs 1.9-4 CPU-s | about 0.5 GB less, about 15 s of `ws` wall; same for run-supervisor's three files | env reads move behind a parameter in production modules | **go, already row `p-nke5kdz2df`**; no new row |
| C. Inline `cfg(test)` blocks moved to `tests/`, then `[lib] test = false` on both crates (throw-away arm `testfalse`: `test = false` added without moving the tests, the upper bound) | 2 units gone: 6.9 CPU-s and 298 MB of test executables (136 + 162 MB); unit CPU-s sum 56.8 → 49.7 / 56.2; quiet wall 15.3 → 14.9 / 16.9 (unchanged: the lib-test units are off the path) | about 0.3 GB, about 9 s of `ws` wall, off the path | about 4000 lines (engine 3080, 2914 of them in `unit_run/run.rs` `resume_tests`; execution 987) all `use super::` private items, so moving them needs private functions made public or a test-only door | **no-go** on its own (gain inside the noise, cost is API widening); ride along if those modules are reworked |
| D. Bulk `json!` replaced (fixture files in tests, typed structs in the lib) | engine lib macro-stats: `json!` 1029 uses expanding to 7602 `json_internal!` calls, 1.56 MB of tokens, the largest expansion in the crate (`format!` 157 KB, derives about 250 KB); the whole expansion pass is 2.5 s and type/borrow check 1.8 s, so `json!` is at most about 2-3 CPU-s of the unit's 6.5. In tests: 874 uses, in binaries off the path whose size is the dependency closure's debug info, not the fixtures | at most a few CPU-s; the path is writes, not expansion | 905 production `json!` sites are output building, not fixtures: a rewrite, not a mechanical swap | **no-go** (measured upper bound; no throw-away rewrite was worth building at this bound) |
| E. Split the engine crate or raise codegen parallelism | engine lib is 4.1 s wall quiet | none: the 250-290 s is the write wait | a crate split | **no-go** |
| F. Build libs before test binaries (two cargo calls) so the engine rlib is written before the link storm | not measured | total bytes unchanged; on a disk-bound build the wall stays bytes / rate | a second gate step | **no-go** |

Workspace-wide note on C: 12 lib/bin targets have zero inline tests and still build a lib-test executable when they
rebuild, but only 3 of them (fgos-land, fgos-human-gate, fgos-workflow: 70 s unit in A-3) are rebuilt when
fgos-process changes. `test = false` there costs no code move but means a `#[test]` added later never runs unless a
guard (like `test/scripts/rust-test-targets.test.mjs`) refuses it. Small gain, new guard: listed as an idea only.

## 3. Conclusions

1. The critical path through fgos-execution and fgos-execution-engine is not a compile-cost problem. Their intrinsic
   cost is about 7 s wall and 11 CPU-s; in the workspace gate the same two units take 147-249 s (execution) and
   244-289 s (engine) because they wait to
   write their outputs behind 16-19 GB of test-executable links.
2. The lever is bytes written per workspace rebuild. Candidate A (-63 % of test-executable bytes in the narrow arm) is
   the largest found; B is already a row. Code-shape changes in the two crates (C, D, E) save at most a few CPU-s
   and are no-go.
3. A machine fact outside the repo: 34 MB/s effective writes on an NVMe drive that is 89-90 % full with swap full.
   Freeing disk space is likely worth as much as any compile change on this machine; for the owner, not a code row.

## 4. For phase 4

- Judge arms by bytes written: `ws` wall tracked bytes at 33-36 MB/s in A-1..A-3.
- Add an arm with `CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=unpacked` (candidate A) beside the debug-level and incremental
  arms; check that a panic backtrace in a test still shows file and line, and that dev and gate alternation in one
  target dir does not rebuild everything (the env changes every unit's fingerprint, deps included).
- Collisions: this phase's `narrow` repeats started in the same second as phase 4's A-1 (09:51:48, base 1, extra
  rebuild after an env toggle) and A-2 (10:16:02, base 3); each added about 1.4-2 GB of writes to that `ws` repeat.
  testfalse 1-2 (11:09) and split 1-2 (11:17) ran between phase 4 repeats.

## Raw repeats

| label | start | wall s | user s | sys s | load 1m start / end | note |
|---|---|---|---|---|---|---|
| warm 1 | 09:20 | 209.4 | 150.0 | 21.6 | 5.55 / 129.6 | fresh target dir, not a measurement |
| base 1 | 09:51:48 | 135.8 | 74.3 | 9.0 | 5.85 / 179.7 | 51 units (proc-macro rebuild after the `RUSTC_BOOTSTRAP` probe), overlapped A-1 |
| base 2 | 10:04 | 15.3 | 50.6 | 6.9 | 5.77 / 5.49 | quiet |
| base 3 | 10:16:00 | 238.8 | 64.1 | 8.7 | 5.94 / 174.0 | overlapped A-2 |
| testfalse 1 | 11:09 | 14.9 | 43.8 | 6.6 | 5.85 / 6.41 | `[lib] test = false` on both crates |
| testfalse 2 | 11:09 | 16.9 | 50.8 | 6.0 | 5.97 / 7.47 | same |
| splitwarm 1 | 11:16 | 17.2 | 95.9 | 12.6 | 5.55 / 5.77 | split-debuginfo, deps rebuilt |
| split 1 | 11:17 | 16.8 | 46.5 | 5.1 | 5.77 / 5.68 | split-debuginfo unpacked |
| split 2 | 11:17 | 15.2 | 48.3 | 5.6 | 5.68 / 6.87 | same |

Only one quiet baseline repeat (base 2); the testfalse and split repeats rebuild the same path units and agree with it
(execution lib 2.6 s, engine lib 4.1-4.5 s). No experimental edit was kept: the `testfalse` `Cargo.toml` lines were
reverted before the split arm, and split was an environment variable only.
