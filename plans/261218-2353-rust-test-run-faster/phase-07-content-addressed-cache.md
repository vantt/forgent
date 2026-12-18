# Phase 7: Content-addressed compile cache (sccache), spike result and decision

Parked: owner decision on sandbox and a new long-lived process; lifts: q-tj56npvbns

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
Recommendation: do not adopt now; adopt only as an opt-in, local-only, per-machine cache if the full-workspace
re-measure below shows more than 1,000 CPU-s saved on a fresh-path run.

## Steps (only if the owner picks option B)

1. Re-measure on the full workspace with the phase 1 protocol, one cold run and one warm fresh-path run, with and
   without sccache; record CPU-s including the server's children.
2. Put the env through the one door: `domains/coding/rust/src/test/run.rs` where cargo is spawned with
   `env: Vec::new(), scrub: true` (the spec's `env` field), gated on the sccache binary being found: `RUSTC_WRAPPER`,
   `SCCACHE_BASEDIRS` (the main checkout and linked worktree root), `SCCACHE_DIR` under the machine's cache root and
   `CARGO_INCREMENTAL=0`. Never `~/.cargo/config.toml`. The land gate gets the same env where its cargo child is built
   (same-target path of `b5b2e09e29`).
3. Server lifecycle: started per run with a bounded idle timeout (never `SCCACHE_IDLE_TIMEOUT=0`), stopped by the
   runner; the cache dir gets a size budget in the shared-target budget rows (phase 13 of 261205-1653).
4. Register the new tool in `packages/distribution/contracts/doctor-registry.v1.json` (install/setup/doctor gate), no
   config default anywhere else.

## Acceptance criteria

1. [core] This phase's record (above) is the one place the spike result lives, so a later session finds why sccache was not adopted by default; no code change in the default path.
2. [debt-ok] Full-workspace re-measure with and without sccache, recorded with CPU-s including the server's children, decides option B.
3. [debt-ok] If option B is chosen: the spawn-port env is proven by one run.rs test over the spawn spec, and a missing sccache binary changes nothing (the run is identical to today).

## Footprint

Now: this phase file only. If option B: `domains/coding/rust/src/test/run.rs`, `domains/coding/rust/tests/`, the land gate's
cargo spawn site, `packages/distribution/contracts/doctor-registry.v1.json`, `changelog.d/`.

## Owner question (one, batched; trust boundary: sandbox and a new long-lived process)

Asked with `fgos questions ask`; the q- id is in plan.md. Option A (recommended): record only. Option B: opt-in local
cache, after the re-measure. Option C: shared cache across machines (rejected in advance: a poisoned entry would run on
every machine).

## Operating risks

- Disk: 114 MB per small crate; a full-workspace cache is multi-GB, needs a budget.
- Server lifecycle: an idle server holds a port and memory; the 2026-11-24 stall involved a server and was never explained.
- Concurrency with other agents: one local server serves all; a hang blocks every build (needs a bounded timeout and a fall back to no wrapper).
- Trust: a cache shared across machines or users is a poisoning surface (a compiled artifact is trusted by key, not re-checked); keep it per machine, per user. Confined seats would need the cache dir and the server socket in their sandbox allowance.

## Rollback

Option A changes nothing. Option B: revert the commit; the cache dir can be removed through its own path.
