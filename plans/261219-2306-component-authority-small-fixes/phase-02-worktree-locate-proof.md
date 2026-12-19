# Phase 2: Locate and model in a stripped worktree: extend the owning proof

Row p-cpqkxefwga. Capability: `code:test`.

## Inputs

- `plans/261219-2306-component-authority-small-fixes/plan.md`: Outcome (the p-cpqkxefwga bullet), criterion 3.
- `fgos backlog show p-cpqkxefwga --json`.
- `domains/coding/rust/src/authority/model_dir.rs` (`model_dir`: no project config in the worktree means the main
  checkout's config is read, and a model directory outside `.fgos/` is joined to the worktree's tree), fixed at
  ee9ee6893e.
- `domains/coding/rust/tests/authority_verb.rs`: `seeded_main_and_linked_worktree` and
  `a_linked_worktree_without_its_own_project_config_reads_the_model_its_main_checkout_configures`.

## Files this phase may write

`domains/coding/rust/tests/authority_verb.rs` only.

## Steps

1. Extend the existing test named above; do not add a new one, because the behaviour it owns ("a stripped linked
   worktree reads the model its main checkout configures") is the same one `locate` and `model` rely on through
   `model_dir`. After the `render --check` assertion, run `authority locate "<a sentence naming a seeded component>"
   --json --dir <wt>` and `authority model --json --dir <wt>` in the same stripped worktree. Assert that `locate` has
   no `authority: "inactive"` and at least one match, and that `model` returns the seeded component rows. Move the
   fixture cleanup after the new assertions.
2. Retitle the test only if its name no longer says what it proves. It must still name the behaviour in plain words,
   with no row or plan id.
3. If the extended test fails, the behaviour is not fixed for `locate` or `model`: stop, record the failure in the
   phase report, and fix `model_dir.rs` only after widening through `fgos supervisor widen` with criterion 3.

## Verify

Pass when all of these are green:

- `cargo test -p fgos-coding --test authority_verb a_linked_worktree_without_its_own_project_config`
- `fgos coding test run --base <branch point>`

## Rollback

Revert the phase commit on the plan branch.
