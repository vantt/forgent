# Phase 7 closing note: opt-in local compile cache and dev profile line tables (p-rqwepjefce)

Worktree `sc13`, branch `plan/sc13`, base origin/main 0a9b55a09d, rebased on 326eaa4931 (commits `c28e243361`, `09038aa73d`, `f5d27e4dce` and the closing commit). The status of the plan and its phases is unchanged
(draft); nothing was pushed or landed. Every number lives in the phase file's implementation record
(`phase-07-content-addressed-cache.md`); this note says what changed and how it was checked.

## What changed

1. Step 5 (commit `c28e243361`): the root `Cargo.toml` sets `[profile.dev] debug = "line-tables-only"` for workspace
   crates and dependencies; the dependency-only `[profile.dev.package."*"]` entry it subsumes is gone, and so is the
   gate-only `CARGO_PROFILE_DEV_DEBUG` env of `run.rs` (L10). The owning heavy-run test now asserts that no child
   overrides a cargo profile and that the root dev profile carries line tables. `rg` finds no other place that sets
   the dev or gate debug level (no `CARGO_PROFILE_*`, `RUSTFLAGS` debuginfo or profile entry in CI or scripts).
2. Steps 2-4 (commit `09038aa73d`, plus the docs commit `f5d27e4dce`): the opt-in local sccache cache.
   - Switch: `verify.compileCache` (`off` | `sccache`, default `off`), global-only, in `core/config-standard/verify.yaml`
     and `core/config-schema/verify.schema.yaml`; no default anywhere else.
   - `run.rs`: a `RunPorts::compile_cache` port, asked once right before the cargo child; its env goes through the one
     spawn (`RUSTC_WRAPPER`, `CARGO_INCREMENTAL=0`, `SCCACHE_BASEDIRS=<checkout>:<main>`, `SCCACHE_DIR` and
     `SCCACHE_SERVER_UDS` in a user-only `~/.cache/fgos/sccache`, `SCCACHE_IDLE_TIMEOUT=600`,
     `SCCACHE_CACHE_SIZE=10G`, `SCCACHE_IGNORE_SERVER_IO_ERROR=1`). sccache must be on PATH and 0.21.0 or later; the
     run starts the server itself with no `SCCACHE_BASEDIRS` of its own (measured: a server-side value wins over the
     build's) and needs `--show-stats` to answer within 15 s. Otherwise it prints why and builds without the cache.
   - Run line: `cargoCompileCache` names the serving sccache version (the server's compiles are not in
     `cargoCpuSeconds`).
   - Doctor row `compile-cache-tool` (`rust:packaging`, machine, report only) in the registry, its adapter in
     `apps/fgos/src/wiring/doctor/packaging.rs`, the generated and hand-written doctor tables, both registered-check
     lists, the one-door declaration of the new spawn site and the regenerated mutation census.
   - The land gate and the release check reach cargo through this run (phase 8's table), so there is no second site.
3. Docs: the how-to line (criterion 4) in `docs/how-to/use-fast-test-feedback-commands.md`, the coding pack's `test`
   description, its component-authority paragraph, and `changelog.d/261219-1400-opt-in-local-compile-cache.md`
   (both changes).

## Results

- Stress check: five concurrent cold builds, 1545 compile requests, one server: all exit 0 in 122-128 s, no stall.
- Fresh build folder, warm cache: CPU-s 519.6 -> 285.6 (-45 %), wall 328 -> 181 s (-45 %), written 11.7 -> 6.9 GB,
  253-257 of 257 Rust units hit. First (cold) cached build: 482 CPU-s, no dearer than none.
- Edit in fgos-process, warm folder: CPU-s 162.6 -> 287.1 (+77 %, the cost of `CARGO_INCREMENTAL=0`), wall
  208 -> 156 s (-25 %), written 7.7 -> 5.1 GB.

- Live check of the production path: the pack binary built from this branch, `fgos-coding test run --only rust`
  for a one-line edit in fgos-coding, with a scratch home whose global config sets `verify.compileCache: sccache`
  and the 0.21.0 binary on PATH: exit 0, the cache folder was created `0700` with the socket in it, the server
  answered (211 Rust misses on its cold cache), and the run line carried `cargoCompileCache: "0.21.0"`.

## Gates

| gate | result |
|---|---|
| `cargo fmt --all --check` | green on the branch before the rebase; after the rebase it reports only `packages/execution/engine/tests/confinement_driver.rs`, which trunk commit f2f49c01c5 landed unformatted (trunk red, not this branch's) |
| `cargo clippy -p fgos-coding --all-targets -- -D warnings`, `cargo clippy -p fgos --all-targets -- -D warnings` | green |
| `cargo test -p fgos-coding --no-fail-fast` | green (lib 100, `all` 155) |
| `cargo test -p fgos-config --no-fail-fast` (the standard and schema tests) | green (6 + 119) |
| `cargo test -p fgos --bin fgos -- doctor` (registry and adapters, the new row's test) | green (215) |
| `node --test test/setup/doctor-registry.test.mjs test/setup/checks-doctor-config.test.mjs`; `node scripts/render-doctor-howto-tables.mjs --check` | green |
| one-door scan; census tests (3 files) | 0 undeclared; 15 of 15. The census is regenerated after the rebase: it also picks up trunk's own drift (bwrap.rs, confinement_driver.rs, propose) |
| `fgos coding plan check` | ok |
| `npm run fgos:dev -- coding test run --base 0a9b55a09d` (the new run.rs, cache off) | cargo green over the whole workspace (2802 s); Node 866 of 868, then 1 red after the rerun: `test/setup/instruction-projections.test.mjs` "in a linked worktree the staged projection files equal a fresh render" fails the same way on the branch point 0a9b55a09d (committed `.fgos/instructions/effective/rules.json` is stale against a fresh render: trunk red); `test/event-store/door-fixtures.test.mjs` passed on the rerun (flaky, also not this branch's) |

Not run here: `test/config/committed-config-render.test.mjs` and `test/architecture.test.mjs` directly (both need an
installed release or the addon in this worktree; the selected run covered what it selected).
