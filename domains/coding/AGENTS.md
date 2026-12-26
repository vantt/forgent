# Coding domain: software changes, bug fixes, tests, plans, backlog rows and repository work

## fgOS Workflow

A session opening in this repo to work an item through its lifecycle loads
`fgos-routing` first (`.claude/skills/fgos-routing/SKILL.md`): it orients
on open work, claims one item through the pull door, then points to
`fgos-coding-discovering`, `fgos-coding-shaping`, `fgos-coding-planning`,
or `fgos-coding-validating` based on where that item's `stage` puts it.

## Pre-land verification

The land door runs no command: it checks only that the branch merges cleanly onto the target and that the target did
not change, since the branch's base, a path the branch also changed. Everything that proves the change is this step,
and it is mandatory. A plan runs it on its plan branch (`<plan slug>/plan`, in the plan-branch worktree) before each
land point, `fgos land <plan slug>/plan`; a single branch outside a plan runs it in its own worktree before
`fgos land <branch>`. Every command is read from `.fgos/config.yaml` at the time you run it, never copied from here.

Around it, on a plan branch:
- Phase verification: a parallel phase runs `fgos coding test run --base <plan slug>/plan` in its own
  worktree before the lead merges it into the plan branch; a sequential phase runs it on the plan branch against the
  commit before its own.
- Integration verification after each wave: the combined-tree gate of `core/skills/_shared/plan-contract.md` section 4
  on the plan branch.
- Refresh against the target: rebase the plan branch between waves and once before a land point, when no parallel
  phase worktree of the plan is live. When a refresh is forced while one is live, merge the target into the plan
  branch instead, so the plan branch's pushed history is not rewritten under the phase branches forked from it. A
  rebased plan branch is published with `fgos plan-branch-push` (a lease on the tip you last saw, own branch only).

1. Rebase the branch onto the target (`git rebase origin/<target>`), within the timing above. Prefer rebase over
   merging the target: a merge moves the merge base, so the land's overlap check then sees only what the target did
   after that merge. On a conflict in a file that `verify.regenerate.run` writes whole, take the target's copy and
   regenerate. Merge by hand any conflict in hand-written content, including every source file the command only
   formats, Rust included, and prose outside a generated block.
2. Run `verify.regenerate.run` and commit what it changed. The confined write seat runs it itself when
   `runner.confinement.regenerateChain` is on (the standard default), else the unit that implements the phase runs
   it; a lead never hand-edits a generated file.
3. Verify: `fgos coding verify --base <target>` on the committed tree. It runs the project's `verify.checks` in
   order (in this repository: the plan contract of every plan the branch changed, the authority diff, the format
   check, citation drift and the affected tests through `fgos coding test run`), stops at the first that fails, and
   writes evidence for the tree under the main checkout's `.fgos/runtime/coding/verify/`. A dirty tree is refused;
   commit first. A confined lead adds `--worktree <path>`: its supervisor runs the verb outside the cage and answers
   with a ticket, read with `fgos request result`.
4. Closing gate: `fgos release check --worktree <path>`.
5. Any rebase or merge of the target after step 3 means steps 2 to 4 again. After a sibling branch was merged in to
   clear `land-sibling-unlanded`, take the target by merge, not by rebase: a rebase drops that merge.

Then `fgos land <branch>`; the host passes the `verify.regenerate.files` globs to the land as derived paths, so no
flag is needed. A land refused `land-base-overlap`: rebase onto the named target, run steps 2 to 4, land again; after
two such refusals on one branch raise `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason
"land-base-overlap twice: <paths>"`. A land refused `land-conflict-aborted` on a generated file: take the target's
copy, regenerate, commit, land again.
