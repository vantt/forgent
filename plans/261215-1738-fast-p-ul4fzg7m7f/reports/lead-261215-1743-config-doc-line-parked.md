# Phase 1 parked: the config file cannot be edited from a phase worktree

Status: parked on the supervisor. Nothing is committed on the branch `fast-p-ul4fzg7m7f/p01`; no test has passed yet.

## Change needed

One comment line of `.fgos/config.yaml`, the `@fgos:doc` line above `runner.confinement.regenerateChain`. The exact
diff is `config-doc-line.patch` beside this file; `git apply --check` accepts it on main at 37e310066e. Commit
4745976c30 changed the schema and standard text of this key to "on by default" / "Default: true.", and the committed
project file still carries the older text. The new text is copied from `core/config-standard/runner.yaml`.

## Why it is parked

- `fgos worktree create` leaves `.fgos/config.yaml` out of the worktree and marks it skip-worktree. Two worker runs
  stopped on the missing file: unit-run-1797331193082-4f2b0b11 and unit-run-1797331307346-69305ccf. The second was
  started although the restore before it had failed, so it could only repeat the first.
- The lead's sandbox cannot clear the mark: `git update-index` fails on `index.lock`, read-only file system. The main
  checkout's config file is read-only there too.
- `fgos can-i` answers `ask` for `config refresh-docs` and for `session write .fgos/config.yaml`.

## The repair the row names does not work yet

The activated host's `fgos config check` reports no doc drift on this file, so its `config refresh-docs` would have
nothing to change: it carries the older schema text. Use the patch, or the working-tree host.

## To lift

From a shell that can write the worktree's git index:

    git -C /home/vantt/projects/forgent-worktrees/261215-1738-fast-p-ul4fzg7m7f-p01 update-index --no-skip-worktree .fgos/config.yaml
    git -C /home/vantt/projects/forgent-worktrees/261215-1738-fast-p-ul4fzg7m7f-p01 restore --source HEAD -- .fgos/config.yaml

Then set the phase to `ready`. The lead runs the one-line unit, has it reviewed and lands with
`fgos land fast-p-ul4fzg7m7f/p01 --test test/config/committed-config-render.test.mjs`.

## Not verified

The render test could not run locally in the main checkout: it stops with `git-addon-not-shipped` before reaching the
assertion. That the patch clears the CI failure is therefore read from the standard file, not measured.
