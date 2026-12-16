## fgOS Workflow

A session opening in this repo to work an item through its lifecycle loads
`fgos-routing` first (`.claude/skills/fgos-routing/SKILL.md`): it orients
on open work, claims one item through the pull door, then points to
`fgos-coding-discovering`, `fgos-coding-exploring`, `fgos-coding-planning`,
or `fgos-coding-validating` based on where that item's `stage` puts it.

## Land-ready close step

Run this in the phase or integration worktree before a branch is pushed and before `fgos release check --worktree`.
Every command is read from `.fgos/config.yaml` at the time you run it, never copied from here.
When `runner.confinement.regenerateChain` is enabled, the confined worker runs `land.regenerate.run` itself as part of closing the worktree.

1. Merge the target branch. On a conflict in a file that `land.regenerate.run` writes whole, take the target's copy and regenerate; merge by hand any conflict in hand-written content, including every Rust file (`apps/**/*.rs`, `packages/**/*.rs`, `test/**/*.rs`) and prose outside a generated block.
2. `cargo fmt --all`.
3. Run `land.regenerate.run`.
4. Run each `land.gates` command whose `when` globs match the branch's changed paths.

Commit the result, then run the full gate.
