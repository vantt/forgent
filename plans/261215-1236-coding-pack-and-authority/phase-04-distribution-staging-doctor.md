# Phase 4 — Distribution, staging, doctor row

**Re-plan 261217.** The release is manifest v2: the content payload sits at `share/fgos/` (not
`libexec/legacy-node/`), listed by the host's `internal source-payload` from `package.json` `files`. The dev host builds
`fgos` and `fgos-node-addon`; the pack is one more `--package`. Release-tree assertions use `share/fgos/domains/...`.

Wave 1. Depends on nothing for coding; its e2e cases need phase 2's binary (run them after merging phase 2, or in phase 10).

## Context links
- `packages/distribution/rust/src/manifest.rs` (`EntriesInfo`, `fgctl_file` at :141-165 is the pattern)
- `packages/distribution/rust/src/release_rows.rs` (release-scope rows) (`check_rust_host_binary_present` :253)
- `packages/distribution/contracts/doctor-registry.v1.json`
- `scripts/build-rust-distribution.mjs:219-300` (stage `bin/fgos`, `bin/fgctl`), `scripts/run-rust-dev-host.mjs:100-160`
  (dev manifest, `cargo build --package fgos --package fgos-node-addon`), `scripts/run-tests.mjs:41-52` (`ensureReleaseArtifacts`)
- `package.json` `files` (`domains` shipped whole; harden added `packages/host-runtime/contracts/command-{manifest,routes}.json`
  to the same array: keep them), `packages/distribution/rust/src/source_payload.rs` (no exclusions)
- `scripts/lib/release-binary-path.mjs`, `scripts/lib/release-targets.mjs` (moved from `src/setup/` by harden `39e0dc3db9`;
  `build-rust-distribution.mjs` and `release-tree.test.mjs` import them from there) <!-- Updated: harden rebase 2026-12-15 -->

## Requirements
1. Manifest: `EntriesInfo.packs: BTreeMap<String, String>` (`#[serde(default, skip_serializing_if = "BTreeMap::is_empty")]`),
   `ReleaseManifest::pack_file(name)` / `pack_files()` with the same rules as `fgctl_file` (canonical relative path,
   matching `files[]` entry) **plus** a key rule: a lowercase word (`[a-z][a-z0-9-]*`). `validate_v1_invariants` calls
   `pack_files()?` beside `fgctl_file()?`, so a malformed entry is refused at every trusted manifest read (RT-10).
   Old releases (no `packs`) still parse. <!-- Updated: Red Team 2026-12-15 -->
2. Stage: `build-rust-distribution.mjs` requires `releaseBinaryPath(outputDir, 'fgos-coding')`, copies it to
   `bin/<its real basename>` (0755; `fgos-coding.exe` on win32, like `fgctl`), writes
   `entries.packs = { coding: \`bin/${path.basename(packBin)}\` }` (RT-14).
   The error text for a missing binary names `cargo build --release --workspace`.
3. Dev host: `run-rust-dev-host.mjs` builds `fgos-coding` in a **separate** cargo call after `fgos`; on failure it
   prints the error and stages no pack (the pack lane answers `pack-not-shipped`, every other verb still runs). On
   success it stages the binary into the run dir and the launcher-door dir like `fgos`, and `devHostManifest`
   (`scripts/lib/dev-host-manifest.mjs`) writes `entries.packs` and a `files[]` entry with its digest (RT-10).
4. `ensureReleaseArtifacts`: add `-p fgos-coding`.
5. Payload: replace `"domains"` in `package.json` `files` with the explicit data entries of each domain
   (`domains/coding/AGENTS.md`, `…/compiled.json`, `…/instructions`, `…/observe`, `…/pack.yaml`,
   `…/registry.yaml`, `…/skills`, `…/slice-kinds.yaml`, `…/specs`, `…/task-specs`, `…/workflows`, and
   `domains/council`, `domains/marketing` whole). Q7. Re-list `git ls-tree --name-only HEAD domains/coding/` at start:
   the list above is the harden end state (unchanged from main) but harden's parked phases may still add or drop one.
6. Doctor: extend the existing row `rust-host-binary-present` (`release_rows.rs:253`, `check_rust_host_binary_present`)
   to also require every `entries.packs` binary present and executable, naming the pack when not; update its registry
   description. Digests stay the release verification's job (RT-10: one integrity check). This is the install gate's
   row for the new runtime dependency; no new row id.
7. Test selection: `scripts/lib/test-deps.mjs` treats `domains/` as a Rust source prefix (`:35,:40`) and maps the
   `fgos-coding` binary to its package in `ARTIFACT_PACKAGES` (`:159,:214`), so `test-affected` runs
   `cargo test -p fgos-coding` for a pack change (RT-15). <!-- Updated: Red Team 2026-12-15 -->

## Related code files (owned exclusively)
- Modify: `packages/distribution/rust/src/manifest.rs`, `packages/distribution/rust/src/release_rows.rs`,
  `packages/distribution/rust/tests/schema_golden.rs` (+ `tests/goldens/*` it pins), the release-rows test file that
  owns `release_rows.rs` (find with `rg -l release_rows packages/distribution/rust/tests`; if none, unit tests in `release_rows.rs`),
  `packages/distribution/contracts/doctor-registry.v1.json` (row description), `scripts/build-rust-distribution.mjs`,
  `scripts/run-rust-dev-host.mjs`, `scripts/lib/dev-host-manifest.mjs`, `scripts/lib/test-deps.mjs` (+ its owning
  test under `test/scripts/`), `scripts/run-tests.mjs` (one line),
  `package.json` (`files`), `test/rust-host/release-tree.test.mjs`, `test/rust-host/dev-host.test.mjs`
- Not owned: `packages/distribution/rust/src/verify.rs` (files[] digests already cover a staged pack; touch only if
  the activation verification must name the pack, then claim it here)

## Tests
- Distribution: extend the manifest golden (`schema_golden.rs`) with a `packs` entry and a release without one;
  `pack_binaries_present_fails_naming_the_pack_when_its_binary_is_missing_or_its_digest_differs` in the
  release-rows owner (extend the existing `rust-host-binary-present` case: a missing pack binary fails naming the pack).
- `test-deps` owning test: a path under `domains/coding/rust/` selects `fgos-coding`.
- `release-tree.test.mjs` (owner of the staged tree): the staged tree has `bin/fgos-coding` listed in `entries.packs`
  and `files[]`, has `libexec/legacy-node/domains/coding/pack.yaml`, and has no `libexec/legacy-node/domains/coding/rust/`;
  plus AC3's case: in the activated fixture, `fgos coding authority model --json` and
  `fgos coding authority check --diff HEAD --json` answer `authority: active`, and one end-to-end approval case
  (`questions ask/answer` on the host, then `coding authority declare --approved-by <q>` succeeds) moved from
  `apps/fgos/tests/authority.rs` (needs phases 2, 6, 8 merged; phase 10 is where it first runs green).
- `dev-host.test.mjs`: the dev manifest names the pack and `npm run fgos:dev -- coding authority model --json` answers.

## Verify
```bash
cargo test -p fgos-distribution
node scripts/run-tests.mjs test/rust-host/release-tree.test.mjs test/rust-host/dev-host.test.mjs   # after phase 10 merge for the route cases
```

## Done when
- A staged release carries and verifies the pack; the doctor row covers it; the payload has no pack sources;
  `test-affected` selects pack tests.
