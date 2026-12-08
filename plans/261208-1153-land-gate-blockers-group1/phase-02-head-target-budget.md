# Phase 2: Each head's cargo directory has a budget

Capability: `code:implement`. Row: `p-sted27obso`. Acceptance criterion 2 (and criterion 14's start-of-run half).

## Inputs

- `packages/distribution/rust/src/targets.rs`: `TargetKind` (Land, Release, Seat, Lane), `list`, `reap`,
  `effective_budgets`, `trim_shared_to_budget_and_floor`, `in_use_by_process`.
- `apps/fgos/src/wiring/worktree.rs:335-390`: `trim_land_target` (one trim over every shared target, holding the land
  merge slot) and `run_targets`.
- `packages/execution/engine/src/confinement/policy/resolver.rs:669`: where the head directory
  `<worktrees>/targets/head-<key>` is made. Read only: the directory stays keyed by the head's role so a rotated head
  finds its build.
- `core/config-standard/cleanup.yaml` and `core/config-schema/cleanup.schema.yaml`; the config fixtures
  `packages/config/contracts/fixtures/registry-defaults.v1.json`, `repo-differences.v1.json`.
- Plan `261205-1653-stabilize-speed-resources-and-flaky-tests` phase 13 (the shared budgets, done): reuse its shape.
- Question Q1 of the plan (the default budget; the standard default is 15 GiB, the project value may differ).

## Footprint

`packages/distribution/rust/src/targets.rs`, `packages/distribution/rust/tests/targets.rs`,
`apps/fgos/src/wiring/worktree.rs`, `core/config-standard/cleanup.yaml`, `core/config-schema/cleanup.schema.yaml`,
`packages/config/contracts/fixtures/registry-defaults.v1.json`, `packages/config/contracts/fixtures/repo-differences.v1.json`,
`.fgos/config.yaml` (only regenerated `@fgos:doc` lines, through the config door), `plans/261208-1153-land-gate-blockers-group1/reports/head-target-budget.md`,
`changelog.d/261208-1153-land-gate-blockers-head-budget.md`.

## Steps

1. Prior art: `git log -S'head-cargo-target'` and `-S'TargetKind::Lane'`; confirm a directory named `head-<key>`
   under `<worktrees>/targets` is the only shape the resolver makes.
2. Measure first (read-only): `fgos worktree targets --json` on this machine; record each head directory's size in
   `reports/head-target-budget.md` as the "before".
3. `targets.rs`: add `TargetKind::Head`. `list` classifies a lane directory whose name starts `head-` as `Head`;
   `reap` keeps it (`kept: head-target`), because its warm build is meant to survive rotation; the trim handles it
   like a shared target, one budget per directory, with the in-use rule (a process uses it: kept whole).
4. `worktree.rs`: `trim_land_target` passes every present head directory with `cleanup.headTargetBudgetGb`; the
   effective budgets (clamp to disk minus floor) sum over all present shared and head targets, so heads shrink in
   proportion when they do not fit. The result JSON lists each head's trim.
5. Add `cleanup.headTargetBudgetGb` to the standard and its schema (Minimum 0, 0 sets no budget, Default 15; doc line
   says it is per head directory and that a build in flight is never trimmed); update the two config fixtures.
6. Regenerate the project `.fgos/config.yaml` doc lines through the config door; if the render would change a key
   value, stop and raise coordination-help (no value changes here).
7. Record the "after" in the report with a fixture directory of known size (the test), and the live sizes after the
   next real trim.

## Verify

Owning proof: `packages/distribution/rust/tests/targets.rs`, run with `cargo test -p fgos-distribution --test targets`:
- an idle head directory over its budget is trimmed to it, oldest outputs first (names the size before and after);
- a head directory a process uses is kept whole;
- `reap` keeps a head directory of a closed lane;
- budgets of shared and head targets that exceed the disk minus the floor are clamped in proportion.

Then `cargo test -p fgos-config` (fixtures) and `cargo test -p fgos --test cli_tests worktree`.

## Rollback

Revert the commit. The key goes with it; a trimmed output is rebuilt by the next build, so nothing is lost.
