---
name: fgos-coding-delivering
user-invocable: false
description: >-
  Deliver a ready coding plan as its lead: worktrees per phase, review of each
  diff, syncs into the plan branch, pre-land verify, land, close. Use when a
  lead runs the delivery of a coding plan. Examples: "the lead started for a
  plan", "run the next wave", "land the plan branch".
---

# fgos-coding-delivering

Before you start, load `fgos-leading` and `fgos-coding-leading`: how to lead this work.

The coding side of leading a plan. The general coordination (claim, tickets, cases and dispatch, parking, widening,
refusals of your runs, close) is `fgos-workflow`, "Leading a plan"; the order and milestones are the plan's workflow.
This skill is the judgment of delivering code and the git mechanics the workflow does not state. The commands of verification are the domain doctrine's
(`domains/coding/AGENTS.md`, pre-land verification), never named here.

## Never

- Implement a phase yourself: a phase goes to a worker. Only the small fix of your decision bound
  (`core/agents/lead.yaml`) is yours. The one exception is a `lane: fast` plan, whose workflow gives you the work.
- Review a fix you wrote yourself.
- Run a hand-made land script.
- Resolve a land conflict by hand in the main checkout.
- Land a phase on the target by itself: only the plan branch lands.
- Rebase a plan or phase branch: branches come together by merge, through `fgos run --sync` ("Bringing branches
  together").
- Run a phase in the plan-branch worktree.
- SIGKILL a test run; stage paths you did not name.

## Plan check blocked, fast plans

A `blocked` claim of `check-plan` means nothing is built from this plan: set it back with
`fgos backlog set plan:<dir> --status draft` and raise
`fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "plan check blocked: <what no longer holds>"`.
A `lane: fast` plan has no plan check and none of the waves below: its workflow is `coding/fix-fast`
(`references/fast-lane.md`).

## Per wave

The plan integrates on one **plan branch**, `<plan slug>/plan`, checked out in one plan-branch worktree
`<plan dir name>-plan` that is made when you start (create it only when `git worktree list` does not hold it) and that
you keep for yourself: you may write it and commit there with `fgos session save`. **Every phase** works on its
own phase branch `<plan slug>/p<NN>` in its own worktree, forked from the plan branch tip: a sequential phase too
(fork it after the phase before it is back), and the one phase of a single-phase plan. Pushing
the plan branch after a phase comes back is what makes the phase durable.

A case is bound to one worktree, so each phase worktree has its own case. The plan is checked once, not once per
case: open every case with `--plan plans/<dir>`, and a case of a plan already checked starts with `plan-validated`
achieved (run no `check-plan` there). It is checked again only when the plan's content changed, or main changed a file
the plan names. Let the first case's check settle before you open the other cases of a wave.

1. **Worktree.** Before creating one, look for it in `git worktree list` and reuse it (a lead that slept, or a restarted
   one, finds its unmerged work in it); create it only when absent. Nothing stores a copy of the path. The plan-branch
   worktree is `<plan dir name>-plan` on `<plan slug>/plan`
   (`fgos worktree create <path> --branch <plan slug>/plan --base <target>`); a phase's is
   `<plan dir name>-p<NN>` on `<plan slug>/p<NN>`
   (`fgos worktree create <path> --branch <plan slug>/p<NN> --base <plan slug>/plan`). The path is absolute, in the
   sibling worktrees directory of the project (`<parent of the project root>/<project directory name>-worktrees/`),
   never inside the project root or your plan directory, and its last segment is unique in the repository (git keys the
   worktree by it). Reuse one worktree for every unit of the same phase.
2. **Run** each phase as a unit inside its case (`fgos-workflow`, "Running work inside a case"), with the phase file as
   the brief. Node tests the phase names run outside the unit's sandbox when the unit could not run them.
3. **Read** each result. The phase has one review, the unit's own `reviewed` pattern: add no second reviewer. A phase
   whose slice is `high` or `critical` rigor seats a `red-team` reader beside it, so dispatch at the slice's rigor,
   never below. Fix blocking findings through another unit in the phase worktree, or yourself on the plan branch once
   the phase is back, when the fix is within your bound (run its tests, commit it with `fgos session save`, and send
   that diff to a reviewer on another model).
4. **Bring the phase back** once it passed its review: "Bringing branches together", one phase at a time. Then remove
   its worktree (`fgos worktree remove <path> --delivered-to <plan slug>/plan`).
5. **Verify the combined tree** after a wave: the integration verification of `../_shared/plan-contract.md` section 4 on
   the plan branch.
6. **Record** the phase's progress through the door (`fgos-workflow`, "Recording progress"): `done` once the phase
   is back on the plan branch.

A check that should change nothing (a regeneration or drift check) is not a writing unit: a writer that changes no
file settles `inconclusive`. Run it through the verify of the worktree or a read-only unit.

## Bringing branches together

A **sync** is a run with no prompt: the runner merges `<ref>` into the worktree's branch and commits. It starts no
worker and spends nothing of the frame unless the merge conflicts; then a worker edits the conflicted files and that
run counts as any other. It is a writing run of that worktree's case, so the case needs its plan check passed and one
writing dispatch left:

    fgos run --sync <ref> --worktree <path> --writes <paths> --case <caseId> --activity scoped-subtask \
      --capability code:implement --route may-instead --reason "sync <ref>"

A conflict is code work, so it asks for `code:implement`. `--writes` takes paths of the plan's footprint (for a phase worktree, the phase's). It does not limit what the merge
brings in, and conflicted files join the worker's scope by themselves. The run answers with a ticket
(`fgos ticket wait <id>`) that names the `unitRunId`; `sync.status` in
`.fgos/assignments/<unitRunId>/unit.json` of the main checkout is `up-to-date`, `merged` or `conflicted`. Your
plan-branch worktree has its own case, opened as any other (`fgos-workflow`, "Running work inside a case"), with the
plan check as its first run.

For each finished phase, one at a time:

| Step | Worktree | Do |
|---|---|---|
| 1 | plan branch | sync `origin/<target>` |
| 2 | phase | sync `<plan slug>/plan`; a conflict is fixed here, by the worker this run starts |
| 3 | phase | only when step 2 answered `merged` or `conflicted`: the phase verification of the domain doctrine; fix a red through another unit here |
| 4 | plan branch | sync `<plan slug>/p<NN>` (no worker: the phase already holds the plan branch), then `fgos plan-branch-push` |

`fgos plan-branch-push` sends only your own `<plan slug>/plan`. A refusal means the remote moved: sync
`origin/<plan slug>/plan` in the plan-branch worktree and push again; refused again, raise `coordination-help`.

A sync whose conflict the worker did not finish leaves the merge open, and no other run can write in that worktree.
Take it off with `fgos run --resume <unitRunId> --abort-sync --worktree <path>` (the branch and its files go back to
what they were before the merge), then sync again, or give the conflict to a stronger worker: the same sync with
`--rigor high`.

## Land point

The plan branch lands with `fgos land <plan slug>/plan` after the pre-land verification of the domain doctrine on the
plan branch: the land door runs no check of its own, so that verification is what proves the branch. The default land
point is the end of the last wave. You may land earlier at the end of a wave whose combined tree passes the pre-land verify
and leaves the target coherent (no later wave must still change what this wave left half-done); say in your report which
you chose and why. Before a land point, sync `origin/<target>` in the plan-branch worktree and verify that
tree. A target that moved after a green verify is no reason to sync and verify again: land, and sync only when the
land refuses `land-base-overlap` or a conflict. A project that has not set up its verify, or wants it cheaper, reads
`references/verify-setup.md`. A land removes no worktree: the landed one and its branch stay, and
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

The domain doctrine's pre-land verification is the closing gate, one command on the committed tip: commit first. It
proves no new red against the target at the branch point, not target-wide green; trunk red it reports goes to a
trunk-red owner. Each `[live-proof]` criterion becomes one named
follow-up row: the closing report names its owner persona and its due instant (default: 24 hours after the release that
carries the plan is activated). Open that row yourself with `fgos backlog add` and set both on it:
`fgos backlog set <id> --not-before <instant> --waiting-on owner:<persona>`. The last land carries that report and
`status: done` in `plan.md` (`fgos-workflow`, "Recording progress"). Then follow the cleanup, debt-recording and done steps of the unit
`ready-plan-runs-unattended` (Rule: in AGENTS.md; set in .fgos/instructions/effective/rules.json). A `[core]` criterion
you cannot meet goes to the owner as a question to accept the close, asked with `stage: close` so the supervisor's moot
drain spares it once the plan is `done`.

## References

- `references/land-refusals.md` — open it when `fgos land` refuses
- `references/verify-setup.md` — open it to set up or tune what a project's verify runs
- `references/fast-lane.md` — open it before running a `lane: fast` plan
