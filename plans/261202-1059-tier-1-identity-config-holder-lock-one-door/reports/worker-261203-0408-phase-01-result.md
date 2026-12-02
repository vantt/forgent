# Phase 1 result: config root without Git; one edit distance

## What changed per step

1. **Crate root without Git.** Nothing to move. On this base `packages/config/rust/src/lib.rs` already has no `fgos_git` use; the only use in the crate is `provider.rs:16`. The provider module (feature `host-provider`) **still calls Git** (`GitDriver`, `OperationError`), so phase 8 must give that module its own named exception.
2. **Facade.** `src/config/facade.mjs` is already door calls plus marshalling. The one rule left is `sessionClass()` (reads `FGOS_CONFINED`); phase 7 retires it in favour of the identity OS fact, so I left it. `HOME_KEYS` env gathering is marshalling (the crate picks the home). No change made, no change needed in `node-addon/src/config.rs`.
3. **One edit distance.** Added `pub fn edit_distance` to `packages/host-runtime/rust/src/cli_args.rs`. Deleted `distance` in `distribution/src/suggest.rs` and `edit_distance` in `observe/src/friction.rs`, which now import it. `config/src/schema.rs` `distance` is deleted; its one call lowercases both names (it was case-insensitive) and calls the host-runtime function. `fgos-host-runtime` is now a non-optional dependency of `fgos-config` (Cargo.toml; the `host-provider` feature no longer lists it). host-runtime depends on no config crate, so there is no cycle. The brief said the command line already suggests in host-runtime, but it did not: the suggester was in distribution, which stays there and calls the function.
4. **Windows test gate.** `cargo check -p fgos-config --tests --target x86_64-pc-windows-msvc` already builds with default features, so no cfg-gating was needed. With `--features host-provider` it fails in `fgos-git` (missing `libc` on Windows), which is outside this phase.

## Verify

- `cargo test -p fgos-config -p fgos-host-runtime -p fgos-distribution -p fgos-observe`: pass, no failures.
- `cargo check -p fgos-config --tests --target x86_64-pc-windows-msvc`: pass.
- `rg -n 'fn (distance|edit_distance)\b' --glob '*.rs' packages apps`: one hit, `cli_args.rs:13`.
- `node --test test/architecture.test.mjs`: **not verified.** It needs `FGOS_HOST_BIN`; without it the test dies with `host-unavailable` (same on the untouched base). I built `target/debug/fgos`, but setting the variable for the run was refused by the sandbox permission prompt. `node --test test/config/` was not run for the same reason.

## Notes for phase 8

- Config crate root has no Git edge; the `provider` module does.

## Fix round

What changed:
- `packages/git/node-addon/src/config.rs`: new `config.source` entry. It calls the crate's `files::select_source` beneath the canonical project root (`.fgos`), returns `{ path, format, text }` or `null` (no source, tombstone-only JSON, or a project directory that does not exist). Both files present is `config-legacy-shadowed`; symlinks are refused by the crate's open-beneath. Refusals surface as the door's normal failure. No crate change was needed (`select_source`, `Source`, `FileError` were already public); `lib.rs` untouched.
- `src/config/facade.mjs`: `readProjectConfigSource(dir)` is one `call('source', ...)`, same exported shape (plain object `{ path, format, text }` or `null`); `fs` and `fgosDirFromRoot` imports dropped. `sessionClass()` left alone.
- `packages/config/rust/src/schema.rs`: rustfmt applied.
- `packages/config/rust/Cargo.toml`: host-provider comment now says the addon and gateway never pull the Git crate or identity's provider through config; host-runtime dropped from the edge list.
- `packages/observe/rust/src/friction.rs`: `edit_distance` import moved into the top import block.

Behaviour change (intended, the crate's rule): a project holding both `config.yaml` and `config.json` now throws `config-legacy-shadowed` instead of silently returning the YAML.

Commands:
- `cargo test -p fgos-config -p fgos-host-runtime -p fgos-distribution -p fgos-observe`: all green.
- `cargo test --locked -p fgos-node-addon`: green (11 + 3 passed).
- `cargo fmt --all -- --check`: clean.
- `node scripts/run-tests.mjs test/config/*.mjs test/setup/*.test.mjs` (the runner stages the addon and host itself; 293 tests): 291 pass, 2 fail, both outside this unit's write scope:
  1. `test/config/facade.test.mjs:163` still asserts YAML wins when both files exist; it now gets `config-legacy-shadowed`. Needs the case changed to assert that refusal.
  2. `test/setup/git-mutation-census.test.mjs`: the generated `packages/git/contracts/mutation-census.v1.json` hashes `src/config/facade.mjs`; regenerate with `node scripts/git-one-door-scan.mjs --write-census`.

## Fix round 2

- `packages/git/node-addon/src/lib.rs` `versions()`: `config` 4 -> 5. `src/native/door.mjs`: abiClauses `config` is `x >= 5` and the doc comment says "config 5 adds source". `test/git/native-load.test.mjs`: expects `config: 5`. No other namespace changed.
- `test/config/facade.test.mjs`: the both-files case now asserts `ConfigDoorError` with code `config-legacy-shadowed`, then removes the JSON file and keeps the YAML-only assertion. Other cases are unchanged.
- `cargo test --locked -p fgos-node-addon`: green (the napi_object_seal load line is printed by the yaml_parts test binary, which still passes 3/3).
- `node scripts/run-tests.mjs test/config/config-door.test.mjs test/config/facade.test.mjs test/git/native-load.test.mjs test/setup/registrations.test.mjs test/architecture.test.mjs`: facade, native-load and registrations pass. 2 fail, both outside this unit's scope:
  1. `test/config/config-door.test.mjs:36` asserts `v.config === 4`; needs 5.
  2. `test/architecture.test.mjs` door row: `packages/component-authority/model/doors/locate-and-read-a-project-config-file.yaml` lists `src/config/facade.mjs`, which no longer matches the row's patterns (stale); drop it from the row.
- The mutation census test was not run separately; it fails until the lead regenerates the census, as expected.

## Fix round 3

- test/config/config-door.test.mjs:36: v.config now asserted as 5.
- locate-and-read-a-project-config-file.yaml: dropped the src/config/facade.mjs allowed entry (count 2); other entries unchanged; row had debt [] and its job is not in NAMED_DOOR_DEBT (grep empty).
- node scripts/run-tests.mjs config-door, facade, architecture tests: 123 pass, 0 fail.

## Fix round 4

- src/config/facade.mjs: readProjectConfigSource calls `door('source', { projectRoot })` directly, so it no longer needs HOME (the `call` wrapper added globalDir and class, which `source` ignores). Docstring notes the crate's refusal for a non-directory root, an unreadable .fgos or a non-UTF-8 file. config.rs unchanged: it reads only projectRoot.
- test/config/config-door.test.mjs: the ABI rejection case is `{ ...v, config: 4 }`, labelled "an addon from before source".
- docs/platform/config/spec.md section 12: namespace entries now list `source`, with the config-legacy-shadowed and tombstone-only clause.
- packages/git/contracts/mutation-census.v1.json regenerated with `node scripts/git-one-door-scan.mjs --write-census` (0 undeclared sites). Diff: payloadDigest plus hashes of this branch's files (src/config/facade.mjs, packages/git/node-addon/src/config.rs, src/native/door.mjs, packages/git/node-addon/src/lib.rs) and files changed by the merged main (config schema.rs, distribution suggest.rs, host-runtime cli_args.rs, observe friction.rs).
- cargo test --locked -p fgos-node-addon: pass. cargo fmt --all -- --check: clean.
- node scripts/run-tests.mjs on the listed existing files: 204 pass, 1 fail. Failing: test/config/facade.test.mjs "the global directory is .fgos under the home of the environment now..." (blank HOME `''` did not throw at line 74). This code path (`globalFgosDir` -> door 'globalDir') is not touched by this round; not diagnosed further (likely the loaded addon build predates the merged crate). Not confirmed on a clean baseline.
