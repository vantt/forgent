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
and it is mandatory. It has one command, `fgos coding verify`; no other check run is required before a land, and
`fgos release check` is not a step of a branch or plan (D-ADR0104). A plan runs it on its plan branch (`<plan slug>/plan`, in the plan-branch worktree) before each
land point, `fgos land <plan slug>/plan`; a single branch outside a plan runs it in its own worktree before
`fgos land <branch>`. Every command is read from `.fgos/config.yaml` at the time you run it, never copied from here.

Around it, on a plan branch:
- Phase verification: every phase works on its own phase branch and runs `fgos coding test run --base <plan slug>/plan`
  in its worktree after syncing the plan branch into it, before the lead syncs it back into the plan branch.
- Integration verification after each wave: the combined-tree gate of `core/skills/_shared/plan-contract.md` section 4
  on the plan branch.
- Branches come together by merge, never by rebase: a lead syncs with `fgos run --sync <ref>`
  (`fgos-coding-delivering`, "Bringing branches together"); a session with no case runs `git merge <ref>`.

1. Merge the target into the branch (`origin/<target>`). A merge moves the merge base, so the land's overlap check then
   sees only what the target did afterwards: step 3 on the merged tree is what proves the two together. On a conflict in
   a file that `verify.regenerate.run` writes whole, take either side and regenerate. Merge by hand any conflict in
   hand-written content, including every source file the command only formats, Rust included, and prose outside a
   generated block.
2. Run `verify.regenerate.run` and commit what it changed. The confined write seat runs it itself when
   `runner.confinement.regenerateChain` is on (the standard default), else the unit that implements the phase runs
   it; a lead never hand-edits a generated file.
3. Verify: `fgos coding verify --base <target>` on the committed tree. It runs the checks of one moment, `before-land`
   unless the caller names another with `--moment <name>` (`verify.moments.<name>`, ordered groups of check names; a
   project may still write `before-land` under its old name `land`):
   every check of a group runs and its reds are reported together. A red check runs again in a clean checkout of the
   merge base, only red ones: red there too with the same failing tests is trunk red and does not fail the branch
   (name it in the report and give it an owner); a new red fails and its author fixes it, as does a red that names no
   failing test for all or part of its failure, since it cannot be compared. A group with a red that counts leaves the
   later ones not started. Which checks a moment runs is
   the project's configuration; never copy the list here or into a skill or plan. It writes evidence for the tree under
   the main checkout's `.fgos/runtime/coding/verify/`. A dirty tree is refused; commit first. A confined lead adds
   `--worktree <path>`: its supervisor runs the verb outside the cage and answers with a ticket, read with
   `fgos ticket list`.
4. After a green verify, land. A target that moved since is no reason to merge it again "to be fresh": the land door
   itself refuses when the move matters. Merge the target and repeat steps 2 and 3 only when the land refuses
   `land-base-overlap` or a conflict.

The other moments are `after-unit` (a unit's changed tests), `after-phase` (the affected tests) and `before-release`
(the whole suite); the pack has an order for each, and `--dirty` verifies the uncommitted tree after a unit or a phase.
A check is compared with the branch point only through the report it writes (`FGOS_VERIFY_REPORT`): `fgos coding test
run` does, a plain `cargo test` or a shell script of the project's own does not, and its red counts.

A red check that names no failing test for all or part of its failure counts against the branch whatever the branch point says, so fix it first. To
learn whether trunk has it too, run that one check by hand in a clean checkout of the target.

Then `fgos land <branch>`; the host passes the `verify.regenerate.files` globs to the land as derived paths, so no
flag is needed. A land refused `land-base-overlap`: merge the named target, run steps 2 and 3, land again; after
two such refusals on one branch raise `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason
"land-base-overlap twice: <paths>"`. A land refused `land-conflict-aborted` on a generated file: merge the target,
regenerate, commit, land again.
