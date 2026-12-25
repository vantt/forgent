---
name: fgos-coding-delivering
user-invocable: false
description: >-
  Deliver a ready coding plan as its lead: worktrees per phase, review of each
  diff, merges into the plan branch, land, refresh, closing gate. Use when a
  lead runs the delivery of a coding plan. Examples: "the lead started for a
  plan", "run the next wave", "land the plan branch".
---

# fgos-coding-delivering

Before you start, load `fgos-leading` and `fgos-coding-leading`: how to lead this work.

The coding side of leading a plan. The general coordination (claim, tickets, cases and dispatch, parking, widening,
refusals of your runs, close) is `fgos-workflow`, "Leading a plan"; the order and milestones are the plan's workflow.
This skill is the judgment of delivering code. The commands of verification are the domain doctrine's
(`domains/coding/AGENTS.md`, pre-land verification), never named here.

## Never

- Implement a phase yourself: a phase goes to a worker. Only the small fix of your decision bound
  (`core/agents/lead.yaml`) is yours.
- Review a fix you wrote yourself.
- Run a hand-made land script.
- Resolve a land conflict by hand in the main checkout.
- Land a phase on the target by itself: only the plan branch lands.
- Refresh the plan branch while a parallel phase worktree of this plan is live.
- SIGKILL a test run; stage paths you did not name.

## The plan check comes first

The case's first activity reads whether the plan is still needed and still true (task-spec `check-plan`). A `blocked`
claim means nothing is built from this plan: set it back with `fgos backlog set plan:<dir> --status draft` and raise
`fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "plan check blocked: <what no longer holds>"`.
A `lane: fast` plan is `withdrawn` instead, as `references/fast-lane.md` says for an escalation.

## Per wave

The plan integrates on one **plan branch**, `<plan slug>/plan`, checked out in one plan-branch worktree
`<plan dir name>-plan` that you create once, before the first wave. Pushing the plan branch after each merge into it is
what makes a finished phase durable. A **sequential** phase (one that cannot start before the previous one ends) runs in
the plan-branch worktree, one commit per phase, with no worktree of its own. The **parallel** phases of one wave
(disjoint footprints) each run in their own worktree and branch, forked from the plan branch tip. A plan with one phase
(a fast plan included) needs no separate plan branch: that phase's branch is the plan branch.

A case is bound to one worktree, so each phase worktree has its own case. A phase worktree branched after a merge
moved the plan branch starts on another commit, so `workflow start` offers no `--inherit` from an earlier case and the
plan reads run again.

1. **Worktree.** Before creating one, look for it in `git worktree list` and reuse it (a lead that slept, or a restarted
   one, finds its unmerged work in it); create it only when absent. Nothing stores a copy of the path. The plan-branch
   worktree is `<plan dir name>-plan` on `<plan slug>/plan`
   (`fgos worktree create <path> --branch <plan slug>/plan --base <target>`); a parallel phase's is
   `<plan dir name>-p<NN>` on `<plan slug>/p<NN>`
   (`fgos worktree create <path> --branch <plan slug>/p<NN> --base <plan slug>/plan`). The path is absolute, in the
   sibling worktrees directory of the project (`<parent of the project root>/<project directory name>-worktrees/`),
   never inside the project root or your plan directory, and its last segment is unique in the repository (git keys the
   worktree by it). Reuse one worktree for every unit of the same phase.
2. **Run** each phase as a unit inside its case (`fgos-workflow`, "Running work inside a case"), with the phase file as
   the brief. Node tests the phase names run outside the unit's sandbox when the unit could not run them.
3. **Review** each result with a `code-reviewer` subagent on the phase's own diff (`git diff <plan slug>/plan...HEAD` of
   a parallel phase's branch, the phase's commit on the plan branch for a sequential one), with the phase file as the
   spec. Fix blocking findings through another unit in the phase worktree, or
   yourself when the fix is within your bound (run its tests, commit it, and send that diff to a reviewer on another
   model). A `lane: fast` plan reviews as
   `references/fast-lane.md` says, not by this step.
4. **Merge** a parallel phase that passed the phase verification of the domain doctrine and its review into the plan
   branch (a unit in the plan-branch worktree), remove its worktree at once
   (`fgos worktree remove <path> --delivered-to <plan slug>/plan`), and push the plan branch
   (`fgos plan-branch-push`, which sends only your own `<plan slug>/plan`, with a lease on the tip you last saw; a
   refusal means the remote moved: fetch, rebase, push again).
5. **Verify the combined tree** after a wave: the integration verification of `../_shared/plan-contract.md` section 4 on
   the plan branch.
6. **Record** the phase's progress through the door (`fgos-workflow`, "Recording progress"): `done` once the phase
   is merged into the plan branch and verified there.

## Land point

The plan branch lands with `fgos land <plan slug>/plan` after the pre-land verification of the domain doctrine on the
plan branch: the land door runs no check of its own, so that verification is what proves the branch. The default land
point is the end of the last wave. You may land earlier at the end of a wave whose combined tree passes the closing gate
and leaves the target coherent (no later wave must still change what this wave left half-done); say in your report which
you chose and why. **Refresh** the plan branch against the target as the doctrine says, between waves and once before a
land point; a phase branch never refreshes itself. A land removes no worktree: the landed one and its branch stay, and
the keeper removes a delivered, clean one once it has been idle for `cleanup.ttlDays` days (a squash land's worktree
counts as delivered by its content). Ask nobody about a worktree: the `fgos keeper run` output and
`.fgos/runtime/keeper/cleanup-kept.json` of the main checkout name what stays, with the refusal code.

A run result's `selfWidened` lists plan-footprint paths the worker wrote beyond its `--writes`. A path that belongs to
another phase of the same wave is a land-conflict risk: land those phases one after the other.

When `fgos land` refuses, open `references/land-refusals.md`. A plan marked `lane: fast` has its own short path: open
`references/fast-lane.md` before its first step.

## The land note

Land the plan branch with a note: `fgos land <plan slug>/plan --note "$(cat <file>)"` (write the file in your scratch
space). It becomes the body of the commit that lands the branch, which the owner reads with
`git log --first-parent main`. In short plain prose: why this way and what was rejected, what is still doubtful, the
lesson. No secrets, no private data, nothing copied from the owner's own words. It is not required and nothing checks
it; a lesson the next lead needs is still recorded as a lesson (`fgos-leading`, "Coach while you lead").

## Close

The domain doctrine's pre-land verification ends with the closing gate `fgos release check --worktree <path>` on the
committed tip (the ticket's `result.tip`): commit first. It proves no new red against the target at the branch point, not
target-wide green; red you did not cause goes to a trunk-red owner. Each `[live-proof]` criterion becomes one named
follow-up row: the closing report names its owner persona and its due instant (default: 24 hours after the release that
carries the plan is activated), which the secretary writes on the row as `notBefore` and
`waitingOn: owner:<persona>`. Then follow the cleanup, debt-recording and done steps of the unit
`ready-plan-runs-unattended` (Rule: in AGENTS.md; set in .fgos/instructions/effective/rules.json). A `[core]` criterion
you cannot meet goes to the owner as a question to accept the close, asked with `stage: close` so the supervisor's moot
drain spares it once the plan is `done`.

## References

- `references/land-refusals.md` — open it when `fgos land` refuses
- `references/fast-lane.md` — open it before running a `lane: fast` plan
