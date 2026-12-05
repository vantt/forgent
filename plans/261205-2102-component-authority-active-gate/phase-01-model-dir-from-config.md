# Phase 1: Model directory from project configuration through one door

Capability: `code:implement`. Rows: `p-glsrogszi7`, `p-yd2a2j6ruy`. Decision: D7.

## Inputs

- `packages/component-authority/rust/src/model.rs:15` (`MODEL_DIR`), `:711` (`Model::load(root)` joins it),
  `:727` (`load_dir`).
- `apps/fgos/src/wiring/authority.rs:233-257`: `is_own_repo` + `model_dir` (own repo keeps
  `packages/component-authority/model`, every other project `.fgos/authority/model` joined through the
  invocation-root door's `.fgos` directory).
- `apps/fgos/src/wiring/portfolio.rs:72-77`: a second lookup (`MODEL_DIR`, then `repo_root/.fgos/authority/model`),
  which disagrees with `model_dir` in another project's linked worktree. Test crates include `portfolio.rs` by
  `#[path]` (`apps/fgos/tests/backlog_add.rs:11`, and `portfolio_check.rs`, `session_write_publish.rs`,
  `migrate_portfolio.rs`, `doc_locate.rs`), which is why `portfolio.rs` cannot call `authority.rs` today.
- `apps/fgos/src/wiring/context_engine/owners.rs:19` calls `model_dir`.
- `src/report/decision-index.mjs:26,40`: a Node copy of the path.
- `render.rs:594,774,1276` and `declare.rs` tests use `Model::load(root)` or the literal.
- Config door: `core/config-standard/*.yaml` + `core/config-schema/*.schema.yaml` (install/setup/doctor gate: a new key
  goes there and nowhere else).

## Files it may write

As in the phase table row 1.

## Steps

1. Register one key, `authority.modelDir`, in `core/config-standard/authority.yaml` and
   `core/config-schema/authority.schema.yaml`: a project-relative path; default `.fgos/authority/model`. A value under
   `.fgos/` is joined through the invocation-root door's `.fgos` directory (today's rule, so a linked worktree of
   another project finds its model); any other value is joined to the project tree. Copy the shape of the most
   recently added small key file (find with `git log --diff-filter=A -- core/config-standard`), and add what the
   config drift checks name.
2. Set `authority.modelDir: packages/component-authority/model` in this repository's `.fgos/config.yaml`, with a
   `@fgos:why` naming D7. Only the `authority` key changes here; `land` and `release` are untouched in this phase.
3. Move `model_dir` into a leaf module `apps/fgos/src/wiring/authority_model_dir.rs` that imports only the config door
   and the invocation-root door (no `crate::routing`, no `questions`), so `portfolio.rs` and the test crates can
   include it. `authority.rs`, `portfolio.rs` and `context_engine/owners.rs` call it; delete `is_own_repo`,
   `PROJECT_MODEL`, `PROJECT_MODEL_DIR` and the second lookup. Test crates that `#[path]`-include `portfolio.rs` add the
   leaf the same way.
4. In the crate: delete `MODEL_DIR` and `Model::load(root)`; every caller passes the directory (`load_dir`).
   `render.rs` takes the model directory from its caller for the note text and views.
5. `src/report/decision-index.mjs` stops computing the path: it asks the host (`fgos authority model --json`, the one
   reader, as `test/architecture.test.mjs:71` does) and treats `authority: inactive` as "no model".
6. Tests: one Rust test in `apps/fgos/tests/authority.rs` with a fixture project that is not fgOS, with a model at
   its configured directory, shows `authority model --json` is active; one shows a linked worktree of that project
   finds the same model through `portfolio.rs`'s area check (p-yd2a2j6ruy done-when). Extend the existing
   `the_fgos_repository_keeps_its_model_in_the_tree_and_every_other_project_under_dot_fgos` test rather than adding a
   twin, and retire the parts whose behaviour moved.

## Verify

`cargo test -p fgos-component-authority`, `cargo test -p fgos --test authority --test backlog_add --test
portfolio_check`, `node --test test/report/decision-index.test.mjs` pass. `git grep -n "MODEL_DIR\|authority/model\""
-- '*.rs' '*.mjs'` shows no hard-coded model path outside the config default and tests' fixtures.

## Rollback

Revert the phase commit; the old constant and both lookups come back unchanged.
