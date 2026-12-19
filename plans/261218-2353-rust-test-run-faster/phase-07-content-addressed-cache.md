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
