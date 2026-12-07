# Fix: model_dir in a stripped linked worktree

## Cause
`authority_model_dir::model_dir(root)` read `authority.modelDir` with `effective_value(root, KEY)`. A worktree made
by the worktree door has no `.fgos` at all (`strip_worktree_state`), so the config snapshot has no `project` layer
and the key fell back to the standard default `.fgos/authority/model`, which resolves to the main checkout's
(absent) model. `authority check --diff` then printed "inactive" and exited 0; `authority model` was inactive too.

## How config is read in a stripped worktree
`packages/config/rust/src/snapshot.rs` reads the project file from `project_root` (the worktree) and, when the
trusted main checkout differs, also `project@trusted`. `scope::trusted_project` takes only `command` subtrees from
the trusted file. So for every other key a stripped worktree sees `project: absent` and the standard/global value
(`config show --path authority.modelDir` in the stripped worktree showed the standard default, provenance
`standard`). The config door is therefore wrong for all non-command keys in a stripped worktree (by design: the
trusted file is a trust anchor for commands, not a fallback). `supervisor.maxLeads` cannot show it here because
this machine's global config sets it. Widening the config door was out of scope.

## Land candidate
`packages/git/rust/src/land.rs` (candidate construction, ~line 632) calls `materialize_committed_state`: the
candidate is an exact commit checkout with its tracked `.fgos` files restored, so it has `.fgos/config.yaml` and the
land gate reads the candidate's own config. Only door-made worker worktrees are stripped.

## Fix
`model_dir` now reads the key from `root` when `root` has a `.fgos` directory, otherwise from the main checkout
(`resolve_invocation_root` with `MainCheckout`, already used for `.fgos/` values). A relative non-`.fgos` value is
still joined to `root`, so `--diff` judges the candidate's own model tree. One resolve call serves both uses.

## Verify
- New wiring proof in `apps/fgos/tests/authority_check.rs`: a linked worktree without `.fgos` of a project whose
  main checkout config sets a non-`.fgos` modelDir is `active` and `check --diff` refuses the new edge (exit 1,
  "new" rows). It fails without the fix (checked by stashing the source change).
- `cargo test -p fgos --test authority_check --test portfolio_check --test migrate_portfolio --test backlog_add`,
  `-p fgos-component-authority`, `cargo fmt --all --check`: green.
- `--test authority`: `authority_render_check_finds_every_view_of_this_repository...` fails in this worktree
  because this machine's main checkout `.fgos/config.yaml` still lacks `authority.modelDir` (it fails the same
  way before the fix); it passes once the config lands.
- End to end: a clone of this branch with a stripped linked worktree (main config carries modelDir), probe edge
  `src/event-store/native.mjs -> ./seal-coalescing.mjs` uncommitted: `authority check --diff HEAD` exits 1 with
  "(new)" port-wiring rows. In this very worktree it still prints inactive, only because the machine's main
  checkout config predates the branch.
