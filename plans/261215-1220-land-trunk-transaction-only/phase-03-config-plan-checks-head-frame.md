# Phase 3 — Config and the plan contract reader

Wave 1. Depends on nothing (codes against the interface contract). Owner: one implementer.

<!-- Updated: Red Team Session 1 - old repo config kept until activation (two-step rollout); release.checks grows by two cheap checks only; plan-file guards enforced in the head land frame (code), not only doctrine; head-request.mjs owned here; migration via migration.v1.json -->
<!-- Updated: Rebase on harden-next-round 2026-12-15 - head land frame is Rust (head_relay.rs): frame work moved to phase 4 (rules/vectors) and phase 7 (port), guard rules to phase 1 (plan_guard); no planFileChangeRefusal, no --base mode; export-command-selectors gone so release.checks gains only cargo fmt; instruction-projections moved to scripts/lib; step-B patch cut from the post-harden config; regenerateChain default true -->

Starts only after harden-next-round landed. The file name keeps its old slug so links stay valid; the head land frame
is no longer this phase's (see the plan's "Rebased on harden-next-round").

## Context Links
- `.fgos/config.yaml` `land:` (`:322-380` on the harden end state), `release:` (after it); `core/config-standard/land.yaml`,
  `core/config-schema/land.schema.yaml`
- Readers of `land.regenerate`: `packages/execution/engine/src/confinement/policy/regenerate.rs:13-31`,
  `core/config-standard/runner.yaml:628` and `core/config-schema/runner.schema.yaml:183` (`regenerateChain` doc, default
  true since `4745976c30`), `scripts/plan-contract-check.mjs:695-737` (`LAND_CONFIG`, harden end state)
- Config door: section bundle `packages/config/rust/src/bundle.rs:17` (pinned by `tests/golden_schema.rs`), retired-key
  list `packages/config/contracts/migration.v1.json` read by `packages/config/rust/src/migrate.rs:192`, trusted-root
  rule `packages/config/rust/tests/golden_snapshot.rs:509,532`

## Overview
1. New config section `verify` holding `verify.regenerate` (moved whole from `land.regenerate`); `land.gates` retired.
   The section `land` is retired in the config door so other projects' files stay readable and are migrated.
2. `release.checks` gains only `cargo fmt --all --check`, the one cheap gate no existing check covers.
3. `scripts/plan-contract-check.mjs` reads `verify.regenerate.files` instead of `land.regenerate.files`; nothing else
   changes in it (the plan-file guards stay Rust: phase 1 moves them, phases 4 and 7 enforce them in the head frame).

## Key Insights
- Gate → new home:
  | `land.gates` entry (harden end state) | after |
  |---|---|
  | `plan-contract-check {plans}` | doctrine pre-land step (`node scripts/plan-contract-check.mjs <plan files>`); the plan-file guards (footprint, host, marker) in the Rust head land frame |
  | `fgos authority check --diff {base}` | doctrine pre-land step; `release.checks` already runs `authority check --all --record` |
  | `check-decision-citation-drift.mjs` | doctrine pre-land step for `plans/backlog/**`, `docs/**` (not in `release.checks`: a red row must not block a release) |
  | `cargo fmt --all --check` | `release.checks` (new entry) |
  | `run-tests.mjs <architecture list> {tests}` | `test-affected.mjs run` in the closing gate selects affected tests; the always-run list is not re-added (whole suite still runs at release) |
  | `cargo test {crates}` | `release.checks` `test-affected.mjs run --only rust` (already); this also runs the `apps/fgos/src/routing.rs` tests that replaced `export-command-selectors --check` (harden `2a167d7ad7`) |
- **Rollout order (red-team FM1).** The repo's project config file is read by the *activated* binary. The old one
  refuses every land `land-gate-missing` when `land.gates` is empty, and refuses an unknown `verify:` section as a
  schema error. So in step A (this plan's land) the file only gains the `release.checks` entry (a key the old binary
  knows). Replacing `land:` with `verify:` is step B of phase 8, landed after the new release is activated. The new
  binary must read a file that still holds `land:` (retired section: migration finding, never an error), which is
  exactly the other-projects case below.
- Other projects: `land.gates` → `retired` row in `migration.v1.json`; `land.regenerate` → moved to `verify.regenerate`
  by the existing migrate path (`migrate.rs`), which `fgctl upgrade`/setup already runs (confirm; if it only runs on
  `fgos config doctor --fix`, the confinement reader must still find the command after upgrade: see Q3). Since
  `regenerateChain` defaults to true for every project (`4745976c30`), a project whose file is not migrated loses the
  seat's regenerate step, not a land: the lead regenerates (Q7 fallback).
- Trust: `verify.regenerate` keeps `x-fgos-scope: both`, `x-fgos-sensitivity: command`, and "the whole entry comes from
  the trusted main checkout" (port `golden_snapshot.rs:509` to `verify`). `protectedConfigPaths` gains `verify` in
  phase 4 (red-team S1); its owning proof `every_command_sensitive_config_key_is_a_protected_config_path` reads this
  phase's schema, so it goes green only on the merged tree (phase 8 step 2).

## Related Code Files (owned by this phase, exclusively)
- Modify: the project config file (step A: add the `release.checks` entry only). Prepare, do not commit to the config
  file here, the step-B diff as `plans/261215-1220-land-trunk-transaction-only/step-b-config.patch`, cut from the
  post-harden file (no selectors gate, no manifests in `files`): delete `land:`, add `verify:` with the regenerate block
  copied verbatim incl. `@fgos:why`, and repoint the `runner.confinement.regenerateChain` doc line (`:276` on main) from
  `land.regenerate.run` to `verify.regenerate.run`, "Default: true". Phase 8 applies it after activation.
- Delete: `core/config-standard/land.yaml`, `core/config-schema/land.schema.yaml`; Create: `core/config-standard/verify.yaml`, `core/config-schema/verify.schema.yaml`
- Modify: `core/config-standard/runner.yaml`, `core/config-schema/runner.schema.yaml` (`regenerateChain` text: `verify.regenerate.run`; default stays true)
- Modify: `packages/config/rust/src/bundle.rs` (if not derived), `packages/config/contracts/migration.v1.json`,
  `packages/config/rust/src/migrate.rs` (the one move row's handling if rows cannot express a move),
  `packages/config/rust/tests/golden_snapshot.rs` (rename the two trusted-root tests to
  `verify_regenerate_comes_whole_from_the_trusted_root_so_a_worktree_without_it_still_reads` and
  `verify_regenerate_in_a_project_file_with_run_and_files_reads_and_one_without_files_is_refused`; Plan 3 extends the
  first by this name), `packages/config/rust/tests/golden_schema.rs`, `packages/config/contracts/fixtures/repo-differences.v1.json`
- Modify: `packages/execution/engine/src/confinement/policy/regenerate.rs`, `packages/execution/engine/tests/confinement_policy.rs`
- Modify: `scripts/plan-contract-check.mjs` (`LAND_CONFIG` → `VERIFY_CONFIG` on `verify.regenerate.files`, `:695-737`,
  through the config door the script uses at start: `src/config/facade.mjs` today, the host if harden 5o replaced it),
  `test/scripts/plan-contract-check.test.mjs` (its fast-lane cases' config fixture)
- Move: `test/config/land-regenerate-formats-rust.test.mjs` → `test/config/verify-regenerate-formats-rust.test.mjs`
  (if harden 5p/5q removed it, nothing to move)
- Modify: `scripts/lib/instruction-projections.mjs:27-28` (comment names `land-regenerate-failed`; was `src/setup/`)

## Tests
- Config crate: the two renamed trusted-root tests; one case (extend `golden_snapshot.rs`'s project-file test) where a
  project file holding `land:` (gates + regenerate) reads without error, reports the retired section, and the migrate
  path rewrites it to `verify.regenerate`.
- `confinement_policy.rs`: repoint the existing `regenerateChain` cases to `verify.regenerate.run` (same behaviour).
- `plan-contract-check.test.mjs`: the fast-lane generated-file case reads `verify.regenerate.files`.

## Verify
```
cargo test -p fgos-config
cargo test -p fgos-execution-engine --test confinement_policy
node scripts/run-tests.mjs test/scripts/plan-contract-check.test.mjs test/config/verify-regenerate-formats-rust.test.mjs
git apply --check plans/261215-1220-land-trunk-transaction-only/step-b-config.patch
```
(this worktree branches before phase 1, so `npm run fgos:dev` still builds.)
