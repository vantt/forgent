# Phase 3 report: the land regenerates the effective rules file

Scope completed: Steps 1, 2 (determined unnecessary and removed), 3, 4, and 6 of
`plans/261201-1240-land-judges-only-what-it-writes/phase-03-land-regenerates-effective-rules.md`.
Step 5 (running the two supervisor host steps and a real rule-unit land) was intentionally not run.

## Step 1 — Compile host proof in a land candidate

In a real `fgos land`, the candidate worktree lives under `<main>/.fgos/runtime/git-candidates`,
and `land.regenerate.run` already invokes `npm run build:skills` (`scripts/build-skill-wrappers.mjs`).
`scripts/build-skill-wrappers.mjs` calls `ensureAddonForScript()` (`scripts/lib/git-addon-stage.mjs`),
which stages an addon and builds/stages a host binary directly from the candidate checkout (explicitly
clearing `FGOS_HOST_BIN` via `{ ...env, FGOS_HOST_BIN: '' }` in `ensureGitAddon` so an activated
release host cannot shadow candidate sources), and then calls `renderSkillSurfaces`
(`src/setup/skill-wrappers.mjs`), which runs `computeInstructionProjection` and
`materializeInstructionProjection` to compile and write `.fgos/instructions/effective/rules.json`.

The earlier `/tmp/fgos-work/` scratch worktree probe tested `computeInstructionProjection` in isolation
without `npm run build:skills`, which did not match a real land candidate.

## Step 2 — `FGOS_HOST_BIN` in the land runner (not needed; removed)

Because `npm run build:skills` already stages a candidate-built host and recompiles
`.fgos/instructions/effective/rules.json` (and ignores an inherited `FGOS_HOST_BIN`), exporting
`FGOS_HOST_BIN` from `Lander::run_logged` is unnecessary. Removed:
- `LandPorts::host_bin` and the `FGOS_HOST_BIN` export in `Lander::run_logged` (`packages/supervision/rust/src/land.rs`)
- `host_bin` wiring in `run_land` (`apps/fgos/src/wiring/supervision.rs`)
- `a_land_command_exports_fgos_host_bin_unless_the_caller_names_one` (`packages/supervision/rust/tests/land.rs`)

## Step 3 — Regenerated tracked `.fgos/` paths in `land`

- `fgos_write_scope::matches` unconditionally returns `Ok(false)` for any path starting with
  `.fgos/`. When `land.regenerate.files` contains `.fgos/instructions/effective/rules.json` (alongside
  globs like `.agents/skills/**`), `branch_attempt` conflict settling, `reusable` trunk-move checks,
  `walk_tree_matching`, and `walk_worktree_matching` would fail to match `.fgos/` paths.
- Added `pub fn matches_including_store(path: &[u8], scope: &[String]) -> Result<bool>` in
  `packages/write-scope/src/lib.rs`, sharing normalization and matching with `matches`:
  - `.fgos/` paths match only `scope` entries whose first segment is literally `.fgos` and that name
    a file or directory literally (no wildcard entries for `.fgos`, so `.fgos/**` or `**` can never
    sweep the store).
  - Non-`.fgos/` paths follow the exact same path as `matches`.
  - Added unit test `matches_including_store_allows_only_literal_fgos_entries` in
    `packages/write-scope/src/lib.rs`.
- `packages/supervision/rust/src/land.rs` calls `fgos_write_scope::matches_including_store` wherever it
  matches against `regen_files` (mapping errors to `land-regenerate-failed`). Footprint judging keeps
  `fgos_write_scope::matches` so branches/units still cannot edit `.fgos/` paths.
- `a_regenerated_tracked_fgos_file_reaches_the_landed_commit_and_a_branch_edit_still_refuses` in
  `packages/supervision/rust/tests/land.rs` proves:
  - A branch modifying only `src.txt` lands with `.fgos/rules.json` regenerated in both the landed
    commit tree (`git show <sha>:.fgos/rules.json`) and the main checkout.
  - A branch that itself edits `.fgos/rules.json` is still refused `land-outside-footprint`.
  - A non-footprint branch whose own `.fgos/rules.json` conflicts with trunk settles via regeneration.

## Step 4 — `reports/land-regenerate-rules.yaml`

Wrote `plans/261201-1240-land-judges-only-what-it-writes/reports/land-regenerate-rules.yaml` in the
list-of-`{set, value}` format accepted by `fgos config patch` (`StrictConfig`), keeping the prior
`land.regenerate` values in a top comment for rollback:
- `land.regenerate.run`: unchanged (`npm run build:skills && node scripts/export-command-selectors.mjs && node scripts/git-one-door-scan.mjs --root . --write-census`).
- `land.regenerate.files`: previous entries plus `.fgos/instructions/effective/rules.json`.
- `land.regenerate.when`: previous entries (`src/**`, `apps/**`, `packages/**`, `bin/**`, `scripts/**`,
  `core/**`, `domains/**`) plus `components/*/instructions/**` and `fgos/agents/**` (dropping
  redundant `core/instructions/**` and `domains/*/instructions/**`, already covered by `core/**` and
  `domains/**`).

Note: running `fgos config patch` inside a confined unit session refuses at the confinement gate
(`config-write-confined`, exit 65) before reading the file, so the supervisor host step applies it.

## Step 6 — Spec update

Updated `docs/platform/agent-context-engine/spec.md` (`Last reviewed: 2026-12-02` and §7) to state
that units edit only rule-unit sources (never `.fgos/instructions/effective/rules.json`), and `fgos land`'s
existing `npm run build:skills` regeneration step recompiles `.fgos/instructions/effective/rules.json`
from the candidate tree (staging a candidate-built host) while `land.regenerate.files` keeps it onto trunk.

## Verification

- `cargo fmt -p fgos-write-scope -p fgos-supervision -p fgos && cargo fmt --all --check`: passed (exit 0).
- `cargo test -p fgos-write-scope`: passed (19 passed, 0 failed, exit 0).
- `cargo test -p fgos-supervision --test land`: passed (108 passed, 0 failed, exit 0).
- `cargo check -p fgos`: passed (exit 0).
