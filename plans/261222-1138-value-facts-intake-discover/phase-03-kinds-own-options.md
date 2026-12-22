# Phase 3: Row kinds own their options

Move the options of the four row kinds into the kind builder so `fgos choose` asks them directly (decision D5).

## Inputs

- `apps/fgos/src/wiring/value_classify.rs`: the option builders (`mission_options`, `tier_options`, `effort_options`, `risk_options`, `size`, `danger`) and the question assembly.
- `packages/choice/rust/src/kinds.rs`: how `domain` and `intent` build their options; `core/choice/kinds.yaml` (the four `row-*` kinds, threshold 0.6).
- `packages/choice/rust/src/choose.rs` (about lines 47 to 53): a kind with no options is reported as `malformed`.
- `apps/fgos/tests/choose_verb.rs`, `apps/fgos/tests/value_classify.rs`, `docs/platform/choice/spec.md`.

## Files this phase may write

`packages/choice/rust/src/kinds.rs`, `packages/choice/rust/src/choose.rs`, `packages/choice/rust/tests/kinds.rs`, `packages/host-runtime/contracts/command-manifest.json`, `core/choice/kinds.yaml`, `apps/fgos/src/wiring/value_classify.rs`, `apps/fgos/tests/value_classify.rs`, `apps/fgos/tests/choose_verb.rs`, `docs/platform/choice/spec.md`

## Steps

1. Move the four option sets to builders in `kinds.rs`, with the same ids and meanings (mission project, workflow, self; tier ship-faster, release-humans, dod, polish; effort S, M, L; risk low, medium, high). The choice crate must not depend on the work-item crate (it depends only on yaml-doc, serde, serde_json, sha2; design principle 2), so the ids and meanings live in `kinds.rs`, and a test in `apps/fgos` pins them equal to `MISSIONS`, `TIERS`, `EFFORTS` and `RISKS` of `value.rs`.
2. Make `value_classify.rs` call the builders instead of its own functions, so the one definition serves both until phase 7 deletes this file.
3. Give a kind that ends with no options a distinct reason (`options-missing`) instead of `malformed`, in `choose.rs` (about line 53); update `packages/choice/rust/tests/kinds.rs` (lines 85 to 93 pin `malformed` today), the `choose` description in `command-manifest.json` (about line 2086 lists the reasons) and the spec (lines 63 to 64 say `malformed` covers missing options). Phase 3 follows phase 2 because both edit the manifest.
4. Tests: `fgos choose --kind row-tier --text <t>` with a fake model answers `chose` or `unsure` from the built-in options; an unknown kind answers `kind-unknown`; a caller-supplied options set still wins over the builder; `options-missing` is answered for a kind that has none.
5. Update the choice spec (kinds list and reasons).

## Verify

`cargo test -p fgos-choice`, `cargo test -p fgos --test all choose_verb value_classify` green; `fgos coding test run --base <branch point>` green.

## Rollback

`git revert` of the phase commit.
