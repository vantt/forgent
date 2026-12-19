# Phase 1: Languages of a project: detected config key from one marker table

Capability: `code:implement`. Decision: D-ADR0100 (one marker table, overridable by project config).

## Inputs

- `plan.md` Approach, "Where the marker table sits".
- `docs/platform/config/spec.md` section 3 (precedence, `detected` rank) and section 8 (detected values).
- `packages/config/rust/src/detect.rs` (`Detectors`, `PathDetectors`), `packages/config/rust/src/provider.rs`
  (where `PathDetectors` is built, about line 318, and `effective_value`), `packages/config/contracts/detected.v1.json`.
- Precedent of a `x-fgos-absent: detected` key: `runner.executor` in `core/config-schema/runner.schema.yaml`.
- Precedent of a key added to `startContext`: commit `8ade321211` (schema, standard, `repo-differences.v1.json`).

## Footprint

core/config-schema/startContext.schema.yaml, core/config-standard/startContext.yaml,
packages/config/contracts/detected.v1.json, packages/config/contracts/fixtures/repo-differences.v1.json,
packages/config/rust/src/detect.rs, packages/config/rust/src/provider.rs, packages/config/rust/tests/detect_path.rs,
docs/platform/config/spec.md

## Steps

1. Add `languageMarkers` to `detected.v1.json`: `{"rust": ["Cargo.toml"], "node": ["package.json"]}`, files at the
   project root, and a sentence in `about`.
2. Add `startContext.languages` to `startContext.schema.yaml`: an array of unique strings (`^[a-z][a-z0-9-]{0,31}$`),
   `x-fgos-scope: project-only` if the schema grammar allows it for this kind (else `both`),
   `x-fgos-absent: detected`; bump the schema `$id` revision. Add the commented placeholder to the standard file the
   way `fgos config standard` prints detected keys.
3. Extend the detected door so a detector can read the project root: the provider already has the project root when
   it builds `PathDetectors`; answer `startContext.languages` with the sorted ids whose any marker file exists at the
   root. Add the marker presence to `fingerprint()` so a cached snapshot is not reused after a marker appears or goes.
   Reuse `PathDetectors` (one detector type) unless the code reads clearer with a second struct composed with it; do
   not add a second door.
4. Record the new path in `repo-differences.v1.json` only if the config fixture test names it.
5. Config spec section 8: one paragraph on the language detection, its table and its fingerprint.

## Verification

- `cargo test -p fgos-config --test detect_path` (owning proof, extended: no marker -> `[]`; `Cargo.toml` -> `["rust"]`;
  both -> `["node", "rust"]`; a project value wins over detection; fingerprint differs when a marker appears).
- `fgos coding test run --base <branch point>`.
- `npm run fgos:dev -- config show startContext.languages` in this repo answers `node`, `rust` with provenance `detected`.

## Rollback

Revert the phase commit on the plan branch; nothing outside the worktree changes.
