# Phase 4: Rust default ladder and lint proposal

Capability: `code:implement`. Decision: D-ADR0099 (Q2 A + B + lint setup).

## Inputs

- `plan.md` Approach, "Default ladder and lint proposal"; acceptance criteria 2 and 3.
- `domains/coding/rust/src/verify.rs` (`verify-checks-undeclared`, `{base}` substitution), `settings.rs`
  (`verify_checks`), `cli.rs` `verify_verb`, `test/toolchain.rs` from phase 3.
- `.github/workflows/ci.yml` step `cargo clippy` (about line 293): `cargo clippy --locked --workspace --all-targets -- -D warnings`.
- `core/config-standard/verify.yaml` and `core/config-schema/verify.schema.yaml` (doc of `verify.checks`).

## Footprint

domains/coding/rust/src/verify.rs, domains/coding/rust/src/settings.rs, domains/coding/rust/src/test/toolchain.rs,
domains/coding/rust/tests/verify.rs, core/config-schema/verify.schema.yaml, core/config-standard/verify.yaml,
docs/platform/component-authority/spec.md, changelog.d/261219-2224-coding-rust-default-ladder.md

## Steps

1. Rust adapter `default_checks()`: `check` = `cargo check --locked --workspace --all-targets`; `clippy` =
   `cargo clippy --locked --workspace --all-targets -- -D warnings`; `build` = `cargo build --locked --workspace`;
   `tests` = `fgos coding test run --base {base}`. Node adapter: none.
2. `verify.rs`: when the configured list is empty, use the active toolchains' defaults (in toolchain order); when that
   is empty too, refuse `verify-checks-undeclared` as today. The evidence keys on the checks actually run (the digest
   of the default list), so a later config change still changes the evidence key.
3. Rust adapter `lint_proposal(root)`: when the root has no `clippy.toml`, no `.clippy.toml` and its `Cargo.toml` has
   no `[lints]` or `[workspace.lints]` table, answer a proposal (the baseline: add `[workspace.lints.clippy]` or a
   `clippy.toml`; the ladder runs clippy with `-D warnings`). `verify` prints it as one `lint baseline:` line and adds
   it to the JSON as `proposals`; only when the default ladder ran. It never writes a file.
4. Schema and standard doc of `verify.checks`: "Default: [] — empty runs the default checks of the project's
   toolchains (Rust: check, clippy, build, affected tests)"; bump the schema `$id` revision.
5. Component-authority spec decision history: "Toolchain port and default ladder in the coding pack" (D-ADR0098,
   D-ADR0099), naming the port file and that config overrides.
6. Changelog fragment.

## Verification

- `cargo test -p fgos-coding --test all verify` (owning proof, extended with: Rust-only fixture runs the four default
  checks in order, with a stub `cargo`/`fgos` on `PATH`; configured checks replace them; no language and no checks
  refuses; lint proposal present/absent; the default clippy argv equals the `cargo clippy` step read from
  `.github/workflows/ci.yml`).
- `fgos coding test run --base <branch point>`; `fgos coding authority check --diff <branch point>`.

## Rollback

Revert the phase commit on the plan branch; nothing outside the worktree changes.
