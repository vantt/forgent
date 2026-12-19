# Phase 7: Content-addressed compile cache (sccache), spike result and decision

Unparked: the owner answered `q-tj56npvbns` with **B** on 2026-12-19 (local, per machine, per user, opt-in cache; never
a shared cache, never on by default). Steps below apply; step 1's full-workspace re-measure is already done (next section).

## Full-workspace measurement (2026-12-19, supersedes the one-crate extrapolation below)

`cargo test --workspace --no-run`, fresh build dir each run, `CARGO_INCREMENTAL=0`, CPU-s = `time -v` of the cargo tree
plus the sccache server's own tree. Records: `~/.cache/fg-exp2/out/`, `out2/` (small logs, machine-local).

| run | CPU-s | wall | Rust hits |
|---|---|---|---|
| no sccache, full debuginfo | 585 | 17:24 (load 90-225) | - |
| sccache 0.10.0 cold, same config | 635 (+9%) | 10:48 | 0 |
| sccache 0.10.0 warm, other path, `SCCACHE_BASEDIRS` | 638 | 9:05 | **0 of 257**: 0.10.0 ignores `SCCACHE_BASEDIRS` |
| sccache 0.21.0 cold, debuginfo off | 526 | 3:11 | 0 of 257 |
| sccache 0.21.0 warm, other path, `SCCACHE_BASEDIRS` | **381 (-28%)** | 2:44 | **206 of 257 (80%)** |

The last two rows set `CARGO_PROFILE_DEV_DEBUG=0` to fit the disk (full-debuginfo builds were 18 GB each); they compare
with each other only. Cache size 349-693 MB. Not cacheable by sccache's own count: 56 `bin` units (every test
executable and build script), 15 proc-macros, 159 other crate-type calls, plus linking.

Consequences: (1) sccache 0.21.0 or later is required; 0.10.0 silently gets zero hits. (2) The "78% of CPU is test
binaries, so at most 22% is cacheable" statement in the spike record below came from `--timings` unit durations taken
under load 40-60; those are wall seconds, not CPU-s, so that ratio and the 1,500-2,200 estimate are void. Measured
saving is 28% CPU on a fresh path, zero in a shared build dir that already holds the units. (3) A whole workspace build
is about 585 CPU-s but took 17 wall minutes: the run is starved by other agents' builds (phase 8), which sccache does
not fix. (4) Not measured: a change in a low crate then rebuild; the 2026-11-24 stall under many concurrent builds.

## Implementation record (2026-12-19, worktree `sc13`, branch `plan/sc13`, base 0a9b55a09d, rebased on 326eaa4931)

Binary: the spike's prebuilt sccache 0.21.0 (x86_64 musl), re-verified against its archive's sha256
(`178e37c0...65c80`), copied into a private folder; nothing installed globally, no `~/.cargo/config.toml` or shell
change. Every measurement used a private `SCCACHE_DIR`, a private socket (`SCCACHE_SERVER_UDS`) and its own build
folders, all deleted at the end.

### Step 1: stress check (the 2026-11-24 stall risk)

Five cold `cargo build -p fgos-coding` at once, each in its own fresh build folder, 24 jobs each, against one
server (private socket, `CARGO_INCREMENTAL=0`, `SCCACHE_BASEDIRS` set), each bounded by a 30-minute timeout, started
at 1-minute load 1.0: 1545 compile requests (1225 executed, more than the 754 of the stall), all five exited 0 in
122-128 s, load peak about 18, `Cache errors 0`, `Cache timeouts 0`. The 10 "compilation failures" in the
statistics are build-script probe compiles that fail by design (every build exited 0). No stall, no hang: adopted.

### Where `SCCACHE_BASEDIRS` is read (measured, decides the server's start)

Build from a second checkout path into a fresh folder, cache warm from the first path, Rust hits / misses:

| server's `SCCACHE_BASEDIRS` | build's `SCCACHE_BASEDIRS` | Rust hits / misses |
|---|---|---|
| unset | the build's own checkout | 209 / 2 |
| the build's own checkout | the same | 209 / 2 |
| a list holding the build's checkout | the build's own checkout | 209 / 2 |
| a path that is not the checkout | the build's own checkout | 191 / 20 (every workspace crate missed) |
| a list holding the build's checkout | a path that is not the checkout | 194 / 17 |

A value on the server wins over the build's; with none on the server, each build's own value is used. So `run.rs`
starts the server itself, with no `SCCACHE_BASEDIRS` in its environment, before the cargo child (a server
auto-started by the first `rustc` call would inherit the first build's checkout and miss every other worktree).

### Step 4: the cache on the new dev profile (`[profile.dev] debug = "line-tables-only"`)

Arm `ws` of the protocol (`cargo test --workspace --no-run`), `CARGO_BUILD_JOBS=8` (the gate's bound), from a
throw-away worktree at the branch head. A repeat started at 1-minute load at most 6 or after at most 300 s of
waiting (other agents kept the load at 20-30; every repeat waited 30-255 s). CPU-s = user+sys of the cargo tree plus
the sccache server's own tree (the server ran in the foreground under `time`, one server per repeat); `written` =
`/proc/diskstats` delta of the whole disk; `out` = the build folder after the repeat. Arm `none` is today's default
(`CARGO_INCREMENTAL` unset); arm `cache` is the env `run.rs` now passes (`RUSTC_WRAPPER`, `CARGO_INCREMENTAL=0`,
`SCCACHE_BASEDIRS=<checkout>:<main>`).

A fresh build folder each repeat (a new worktree with its own build folder, or one after a clean), the cache warm
from a build at another checkout path, interleaved:

| rep | start | wall s | CPU-s (cargo + server) | written GB | out GB | Rust hits | load 1m start / end |
|---|---|---|---|---|---|---|---|
| cache cold (warm-up, other path) | 16:44 | 260.4 | 482.4 (268.6 + 213.8) | 8.0 | 10.8 | 0 / 257 | 6.0 / 61.4 |
| none 1 | 16:52 | 366.9 | 523.0 | 11.7 | 15.0 | | 5.8 / 21.9 |
| cache 1 | 17:00 | 182.6 | 307.3 (277.4 + 29.9) | 7.1 | 10.8 | 253 / 257 | 5.6 / 52.0 |
| none 2 | 17:07 | 327.5 | 519.6 | 11.8 | 15.0 | | 5.9 / 23.3 |
| cache 2 | 17:15 | 167.5 | 285.6 (269.5 + 16.1) | 6.9 | 10.8 | 257 / 257 | 5.9 / 42.6 |
| none 3 | 17:20 | 328.3 | 500.8 | 11.4 | 15.0 | | 5.9 / 24.9 |
| cache 3 | 17:27 | 180.7 | 283.7 (267.6 + 16.1) | 6.9 | 10.8 | 257 / 257 | 5.5 / 44.6 |
| **median none / cache** | | **328.3 / 180.7 (-45 %)** | **519.6 / 285.6 (-45 %)** | **11.7 / 6.9 (-41 %)** | **15.0 / 10.8** | | |

The first cached build costs no more than an uncached one (482 vs 520 CPU-s). The cache held 288-299 MB after it.

A warm build folder per arm, a one-line edit in `packages/process/rust/src/lib.rs` (a new public constant; nearly
every workspace crate depends on fgos-process) before each pair, 27 packages rebuilt, interleaved (warm-ups: none
529.4 CPU-s, cache 313.7 CPU-s with 238 / 257 hits):

| rep | wall s none / cache | CPU-s none / cache (cargo + server) | written GB none / cache | Rust hits (cache) |
|---|---|---|---|---|
| 1 | 309.8 / 155.7 | 166.3 / 293.4 (232.4 + 61.0) | 11.1 / 5.7 | 0 / 22 |
| 2 | 207.8 / 153.5 | 159.3 / 283.7 (225.3 + 58.4) | 7.5 / 4.9 | 0 / 22 |
| 3 | 205.3 / 160.4 | 162.6 / 287.1 (228.2 + 58.9) | 7.7 / 5.1 | 0 / 22 |
| **median** | **207.8 / 155.7 (-25 %)** | **162.6 / 287.1 (+77 %)** | **7.7 / 5.1 (-34 %)** | |

Build folders at the end: none 17 GB (incremental state), cache 11 GB. The cache grew by about 66 MB per edit.

Reading: on a fresh path the cache halves CPU-s and wall (it serves 253-257 of 257 cacheable units; test
executables, build scripts, proc-macros and linking stay uncached). After an edit to a low crate in a warm folder
nothing below the edit hits (every rebuilt unit depends on the edited crate), so the cost is `CARGO_INCREMENTAL=0`:
+77 % CPU-s, but -25 % wall and -34 % bytes written, since incremental state is what the disk-bound build writes.
That trade (fresh worktrees and cleaned folders much cheaper, the edit loop dearer in CPU, cheaper in wall) is a
per-user choice, which is what the opt-in switch is. Not measured: the cache with incremental kept (sccache cannot
cache incremental units at all), more than five concurrent builds against one server.

### Closing note

Criteria: 1 [core] met (this record; the default path is unchanged: with `verify.compileCache` off the cargo child's
env is exactly today's, asserted by the owning heavy-run test). 2 [core] met (step 1 above, no hang). 3 [core] met
(`a_heavy_run_holds_the_full_suite_lock_across_node_and_cargo_and_marks_the_node_child` over the spawn spec, off and
on; `the_compile_cache_needs_sccache_0_21_and_starts_a_user_only_server_without_bases` for a pre-0.21 binary, the
user-only folder and the server's start). 4 [debt-ok] met (`docs/how-to/use-fast-test-feedback-commands.md`, the
unit `fgos doc locate` ranked for the draft). 5 [core] met (commit `c28e243361`; `rg CARGO_PROFILE_DEV_DEBUG` finds
no code; the dependency-only `[profile.dev.package."*"]` entry is folded into `[profile.dev]`). Closing report:
`reports/implement-261219-1643-phase-07-closing.md`.

## Prior art (read before this phase, so it is not rediscovered)

- Row `p-vyzy7isj3z` (archived, wontfix/dropped) asked "stop rebuilding the same code on every machine". Its cause list
  named a machine-wide sccache wrapper in `~/.cargo/config.toml` that stalled two builds at once on 2026-11-24
  (754 requests, 509 executed, 0 hits, cargo waiting on a futex). The cause of the stall was never proven
  (`ds-e6j4mqobei` V2, N4). The row was not killed by an sccache verdict: the discussions chose other fixes first. `ds-sk6z2kthec`
  D3 and L5 settled "one Cargo target per machine, land gates without sccache (`RUSTC_WRAPPER=` in the gate's own
  environment)". Commit `b5b2e09e29` (2026-11-27) made the land gates and regeneration build into one Cargo target under
  the main checkout, and the sccache wrapper was removed from the machine config (no `sccache` string remains in code or
  config; `git log -S'sccache'` finds only docs and plans, no code removal commit). So the old fear was fresh-target-per-candidate cost; that one is already
  paid by the shared target.
- Target directory choice today: `scripts/run-tests.mjs:46-50` uses `env.CARGO_TARGET_DIR || cwd/target` (a fresh
  `target/` in each worktree unless the env names one); `fgos coding test run` inherits the caller env (this machine sets
  one shared `CARGO_TARGET_DIR`); the land gate uses one target under main. Cargo keys workspace units by package path, so
  a new worktree path inside a shared target still recompiles the workspace crates once.

## Spike result (measured 2026-12-19, sccache 0.21.0 prebuilt, checksum verified, private server and cache dir, crate `fgos-observe`, `cargo test --no-run`, cold build dir each run, CPU-s = cargo tree user+sys plus the sccache server's own rustc children)

| run | what | CPU-s | hits / misses |
|---|---|---|---|
| A | no sccache, default incremental | 78.0 | - |
| B1 | sccache cold, default incremental | not comparable (server CPU not counted) | 0 / 79; `incremental` blocked 18 units, `crate-type (bin)` 18, proc-macro 5 |
| B2 | sccache cold, `CARGO_INCREMENTAL=0`, worktree 1 | 78.0 | 0 / 94 |
| C | warm, same source, worktree 2 at another path | 53.7 | 67 / 27 (misses: path-dependent keys) |
| D1 | `--remap-path-prefix=<worktree>=.` via RUSTFLAGS only | 90.4 (both runs 262 requests) | 0 hits: the flag carries the worktree path, so every key differs, deps included |
| D2 | warm, `SCCACHE_BASEDIRS=<w1>:<w2>`, no remap | 22.3 | 94 / 0 |
| D3 | warm, basedirs plus remap in both | 23.0 | 94 / 0 |
| E1 | D2 then one line changed in a leaf file of the crate | 29.3 | 93 / 1 (only the edited lib recompiles) |
| F | two cold builds at once on one server | wall 21.9 s and 21.8 s, both exit 0 | no stall; duplicate work only (57 hits / 131 misses) |

Findings:
1. Debuginfo paths were not the reason for the misses in C. The absolute worktree path in the rustc arguments and
   environment was; `SCCACHE_BASEDIRS` fixes it (D2). A per-worktree remap flag without basedirs is worse (D1).
2. Cacheable: lib/rlib units of registry crates and workspace crates, with `CARGO_INCREMENTAL=0` (the dev profile's
   incremental mode makes every workspace member non-cacheable; the previous one-crate experiment priced
   `CARGO_INCREMENTAL=0` at -13% CPU by itself).
3. Not cacheable, by sccache's own reasons: `crate-type (bin)` (this holds every test executable and every build
   script; 18 units here, 3 of them test binaries), `crate-type (proc-macro)` (5), and the linking step. The test binaries
   are 78% of the workspace CPU (8412 of 10838 CPU-s), so the cache cannot touch the dominant cost.
4. The old stall was not reproduced: two concurrent builds against one server finished together. One small crate is
   not proof that 754 requests cannot stall again (that machine ran an 8 GiB shared cache under load 10-15).
5. Cost of the spike: peak 16 GB scratch (cold targets 1.8 GB each); cache size 114 MB for one crate.

## Verdict (estimates are flagged)

For `fgos-observe` the warm fresh-path build fell from 78.0 to 22.3 CPU-s (-71%), of which about 16 CPU-s is the three
test binaries and the build scripts that stay uncached. Extrapolated to the workspace (ESTIMATE, not measured): at most the non-test 22% of
10838 CPU-s is cacheable, so about 1,500-2,200 CPU-s saved on the first compile of a new path, and the saving is zero
when a shared target already holds the units for the same path. A rebuild after a change in a low crate cascades to every
dependent's lib (E1 only measured a leaf). This is a modest gain on a run whose cost is test-binary compile and link
(phases 3, 5 and 6 attack those directly), against a new runtime dependency, a long-lived server and a cache dir.
Outcome: the owner chose B (opt-in, local). The full-workspace measurement above replaces this paragraph's estimates.

## Steps (owner picked option B)

1. Done: the full-workspace re-measure (section above). Remaining before code: one stress check of the stall risk,
   four to six concurrent cold builds against one server on the real machine load, bounded by a timeout; if the server
   hangs, stop and report, do not adopt.
2. Opt-in, off by default: put the env through the one door: `domains/coding/rust/src/test/run.rs` where cargo is spawned with
   `env: Vec::new(), scrub: true` (the spec's `env` field), gated on the sccache binary being found: `RUSTC_WRAPPER`,
   `SCCACHE_BASEDIRS` (the main checkout and linked worktree root), `SCCACHE_DIR` under the machine's cache root and
   `CARGO_INCREMENTAL=0`; sccache 0.21.0 or later, an older binary counts as absent. Enabled only when the caller sets
   an opt-in switch (name chosen by the phase author, registered in `core/config-standard`), never by default. Never
   `~/.cargo/config.toml`. The land gate gets the same env where its cargo child is built
   (same-target path of `b5b2e09e29`).
3. Server lifecycle: started per run with a bounded idle timeout (never `SCCACHE_IDLE_TIMEOUT=0`), stopped by the
   runner; the cache dir gets a size budget in the shared-target budget rows (phase 13 of 261205-1653).
4. Register the new tool in `packages/distribution/contracts/doctor-registry.v1.json` (install/setup/doctor gate), no
   config default anywhere else.

5. Owner decision 2026-12-19 (after phase 4 landed `ddf03a9763`, before this phase starts; runs after phase 8 lands):
   set `[profile.dev] debug = "line-tables-only"` in the root `Cargo.toml` and retire the gate-only
   `CARGO_PROFILE_DEV_DEBUG` env that phase 4 added in `run.rs` (L10: one setting, old path deleted in the same change).
   Why: phase 4 measured line tables at -36% CPU-s and -56% bytes written for the gate; dev builds get the same saving,
   and a build folder shared by dev and gate builds no longer holds two sets of outputs (about 12 GB extra, about
   500 CPU-s on the first gate run). Cost: a debugger shows no variable or type info; panic backtraces keep file and
   line (checked in phase 4). Release profile unchanged. The first build after the switch recompiles every unit once in
   each build folder (phase 4 measured 688 CPU-s and +15 GB for that kind of switch), so measure the sccache arms of
   this phase on the new profile, and do it after phase 8's before and after measurement so neither is disturbed.

## Acceptance criteria

1. [core] This phase's record (above) is the one place the spike and full-workspace results live; the default path is unchanged (cache off unless opted in).
2. [core] The concurrent-build stress check of step 1 is recorded with its result; a hang stops the phase.
3. [core] The opt-in env is proven by one run.rs test over the spawn spec, and with the switch off or a missing or pre-0.21 sccache binary the run is identical to today.
4. [debt-ok] A short how-to line for turning the cache on, through the documentation write door (`fgos doc locate`).
5. [core] The root `Cargo.toml` dev profile carries `debug = "line-tables-only"`, the gate-only env and its run.rs test assertion are removed or moved to assert the profile, and no other place sets the debug level for dev or gate builds.

## Footprint

Now: this phase file only. If option B: `Cargo.toml` (dev profile, step 5), `domains/coding/rust/src/test/run.rs`, `domains/coding/rust/tests/`, the land gate's
cargo spawn site, `packages/distribution/contracts/doctor-registry.v1.json`, `changelog.d/`.
Touched as well (implementation record): `domains/coding/rust/src/cli.rs` (the port), `core/config-standard/verify.yaml`
and `core/config-schema/verify.schema.yaml` (the switch), `apps/fgos/src/wiring/doctor/` (the row's adapter), the
doctor docs the registry tests read, `scripts/lib/git-one-door-declarations.v1.json` and the mutation census, the
coding pack's `test` description and its component-authority paragraph, and the how-to of the run.

## Owner question (one, batched; trust boundary: sandbox and a new long-lived process)

Asked with `fgos questions ask`; the q- id is in plan.md. Answered B by the owner on 2026-12-19. Option A (was recommended): record only. Option B: opt-in local
cache, after the re-measure. Option C: shared cache across machines (rejected in advance: a poisoned entry would run on
every machine).

## Operating risks

- Disk: 114 MB per small crate; a full-workspace cache is multi-GB, needs a budget.
- Server lifecycle: an idle server holds a port and memory; the 2026-11-24 stall involved a server and was never explained.
- Concurrency with other agents: one local server serves all; a hang blocks every build (needs a bounded timeout and a fall back to no wrapper).
- Trust: a cache shared across machines or users is a poisoning surface (a compiled artifact is trusted by key, not re-checked); keep it per machine, per user. Confined seats would need the cache dir and the server socket in their sandbox allowance.

## Rollback

Option A changes nothing. Option B: revert the commit; the cache dir can be removed through its own path.
