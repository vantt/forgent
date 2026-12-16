# Phase 5 — Config keys and settings reader

> Re-plan 261217: as written; stop-check holds (`protectedConfigPaths` contains `verify` on main).

Wave 1. Depends on Plan 1 (section `verify` exists, incl. its project-config step B) and Plan 2 (pack depends on
`fgos-config` feature `host-provider`). One implementer.

## Context links
- Plan 1 phase 3: `core/config-standard/verify.yaml`, `core/config-schema/verify.schema.yaml` (`verify.regenerate`,
  `x-fgos-scope: both`, `x-fgos-sensitivity: command`, trusted-root rule ported to `golden_snapshot.rs`)
- Pattern of a command list read from the trusted root: `core/config-schema/land.schema.yaml:10-36`;
  `packages/config/rust/tests/golden_snapshot.rs:509` (`land_regenerate_comes_whole_from_the_trusted_root…`, renamed by Plan 1)
- `packages/config/rust/src/provider.rs:346` (`effective_value`), `bundle.rs:17` (section bundle), `tests/golden_schema.rs`
- Install gate (`core/instructions/install-setup-doctor-gate.md`): new keys only in `core/config-standard` +
  `core/config-schema`; no doctor row (cargo/node are reached only when the project declares them; a failure is a
  reason in the plan/run answer).

## Requirements
1. Keys under `verify` (each with `@fgos:doc`, default, schema):
   - `checks`: list of `{name: string, run: [string, …] (≥1)}`; default `[]`;
     `x-fgos-sensitivity: command`, whole list from the trusted main checkout (like `verify.regenerate`).
     Doc: "Commands `fgos coding verify` runs in order in the branch worktree, no shell; the word `{base}` is replaced
     by the merge base." No `when` (red team R14: every fgOS check is cheap or self-selecting).
   - `tests.node.run`: `[string, …]` or null; default null (no Node tests). <!-- Updated: Red Team 2026-12-15 --> **Trusted root**, like `checks`
     (`x-fgos-sensitivity: command`, `x-fgos-scope: project-only`): a branch must not choose the runner whose result
     its `verify` evidence records as passed (red team R1). A branch that changes its runner lands that change first.
     Doc names the env protocol: the runner gets the selected files appended, then the args after `--`; it must append
     each failing test file's absolute path to `FGOS_TEST_FAILED_FILES_TO`, write dependency records to
     `FGOS_TEST_DEP_RECORD_TO` when set, and not queue when `FGOS_FULL_SUITE_QUEUE_HELD=1`.
   - `tests.node.files`: globs; default `["test/**/*.test.mjs"]`.
   - `tests.node.weights`: project-relative JSON file with `fileCpu: {path: seconds}`, or null; default null.
   - `tests.rust.artifacts`: map file name → cargo package; default `{}`.
   All `tests.*` keys: trusted root, `x-fgos-scope: project-only` (one policy source for what "tests passed" means).
   `files` and `weights` must be project-relative: absolute paths, `..` segments and symlinked parents are refused by
   the settings reader (reuse `fgos_write_scope::canonicalize`); file contents never appear in an error (red team R22).
   `rust.sourcePrefixes` is **not** a key (red team R15): prefixes are always derived from the crate dirs.
2. <!-- Updated: Rebase on harden-next-round 2026-12-15 --> `protectedConfigPaths` holds `verify`: Plan 1 adds it
   (today, on main and unchanged on the harden end state, the list holds `land` and `release`:
   `packages/session-host/contracts/head-permissions.v1.json:11`). Stop-check at start:
   `git show origin/main:packages/session-host/contracts/head-permissions.v1.json | grep -o '"protectedConfigPaths": \[[^]]*\]'`
   must contain `"verify"`; if absent, stop and raise it as a Plan 1 gap (it is Plan 1's file).
   Harden adds one test to `packages/config/rust/tests/golden_standard.rs` (secretary bypass pane) and changes no
   `core/config-standard` / `core/config-schema` file: no collision for this phase.
3. `domains/coding/rust/src/settings.rs` — contract items; each value via
   `fgos_config::provider::effective_value(root, "<path>")`, absent → default above; a malformed value →
   `Err("<path>: <why>")` (the CLI turns it into exit `precondition`). `weights(root, settings)` reads the file
   (absent → empty map).

## Owned files
- Modify: `core/config-standard/verify.yaml`, `core/config-schema/verify.schema.yaml`,
  `packages/config/rust/tests/golden_snapshot.rs` (one new test), `packages/config/rust/tests/golden_schema.rs`
  (pinned bundle, if it lists keys), `packages/config/contracts/fixtures/*` only if a golden pins the section text
- Create: `domains/coding/rust/src/settings.rs` (unit tests inline over a temp project with `.fgos/config.yaml`)

## Tests
- Config crate: `verify_checks_and_tests_come_only_from_the_trusted_root_and_never_from_the_global_layer` (extends the
  Plan 1 trusted-root test file: a worktree's own `verify.checks`/`verify.tests` are ignored, the main checkout's are
  read; a `~/.fgos` value of `verify.tests.node.run` is refused as project-only).
- `settings::tests::absent_keys_read_as_defaults_and_declared_values_as_written`,
  `settings::tests::an_absolute_or_parent_escaping_weights_or_files_path_is_refused_without_echoing_contents`.

## Verify
```bash
cargo test -p fgos-config
cargo test -p fgos-coding settings::
npm run fgos:dev -- config show verify   # after phase 10 merge; keys listed with defaults
```

## Done when
- Five keys registered with docs and schema; trusted-root rule proven; settings reader green.
