# Phase 1 report: model directory from project configuration

## What changed
- New config key `authority.modelDir` (default `.fgos/authority/model`) in `core/config-standard/authority.yaml` and
  `core/config-schema/authority.schema.yaml`; registered in `packages/config/rust/src/bundle.rs` and recorded as a
  standard-only section in `packages/config/contracts/fixtures/repo-differences.v1.json` (the config drift checks name both).
  This repository's `.fgos/config.yaml` sets it to `packages/component-authority/model` with a `@fgos:why`.
- One door: `apps/fgos/src/wiring/authority_model_dir.rs` (leaf: config door + invocation-root door only). A value under
  `.fgos/` is joined to the `.fgos` directory of the main checkout (`RootPolicy::MainCheckout`), so a linked worktree finds
  the main checkout's model; anything else joins the project tree; absolute or `..` values are refused.
- `authority.rs`, `portfolio.rs` (`load_area_model`) and `context_engine/owners.rs` call it. The four test crates that
  `#[path]`-include `portfolio.rs` include the leaf the same way.
- Crate `fgos-component-authority`: `MODEL_DIR` and `Model::load(root)` deleted; `compute_views`, `check_views`,
  `write_views`, `build_holder_view_preview` take the model directory; the generated-block note names it (relative to the
  repository root), byte-identical for this repository.
- `src/report/decision-index.mjs` no longer computes a path; it asks `fgos authority model --json` and treats `inactive`
  as no model.
- Command description (registry + manifest), component-authority spec, changelog fragment updated.

## Reused / deleted
- Deleted: `is_own_repo`, `PROJECT_MODEL`, `PROJECT_MODEL_DIR`, the second lookup in `portfolio.rs`, `MODEL_DIR`, `Model::load`,
  the Node `MODEL_DIR`/existsSync guard.
- `declare` still re-renders views only where the root holds the component's own contract; that predicate is now the private
  `carries_views` (it decides whether view documents exist, not where the model is).
- Finding: the old code resolved `.fgos` with `dir: Some(root)`, which the door takes as given, so a linked worktree never
  reached the main checkout's `.fgos`. The leaf uses `MainCheckout` instead, which fixes that disagreement.

## Tests
- Retired/rewrote `the_fgos_repository_keeps_its_model_in_the_tree_and_every_other_project_under_dot_fgos` (unit, authority.rs) as
  `the_model_directory_is_the_configured_one_under_dot_fgos_by_default_and_in_the_tree_when_configured` (default, in-tree, escaping value refused).
- Added `a_project_that_is_not_fgos_is_active_through_the_model_directory_its_configuration_names` (tests/authority.rs) and
  `a_linked_worktree_of_a_project_finds_the_model_of_its_main_checkout_for_the_area_check` (tests/portfolio_check.rs).
- Fixtures that copied the model to `packages/...` now use the default `.fgos/authority/model` or write the config key.

## Verify (CARGO_TARGET_DIR=.../targets/cag-p01, -j 6)
- `cargo test -p fgos-component-authority` pass
- `cargo test -p fgos --test authority --test backlog_add --test portfolio_check --test session_write_publish --test migrate_portfolio --test doc_locate` pass
- `cargo test -p fgos --bin fgos authority` and `context_engine` pass
- `cargo test -p fgos-config` pass
- `node --test test/report/decision-index.test.mjs` pass (also with FGOS_HOST_BIN set to the dev build)
- `cargo fmt --all --check` pass
- `git grep -n "MODEL_DIR\|authority/model\"" -- '*.rs' '*.mjs'` leaves only test fixtures and the render tests' fixture constant.
- `npm run fgos:dev -- authority render --check`: no drift.

## Deferred
- Nothing. `.fgos/config.yaml` was skip-worktree in the worktree; the flag was cleared so the edit is tracked.
