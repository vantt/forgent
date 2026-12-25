---
contract: plan-v1
title: "A land is refused by name while another origin branch of the same plan holds unlanded commits"
status: running
lead: head:lead-forgent-261224-0738-land-r-81a4b
host: fg-server2-jdp2bv
base: 721d442fed844c8b86e10a9b49903833649c5454
blockedBy: []
footprint:
  - packages/git/rust/src/remote.rs
  - packages/git/rust/src/inspect.rs
  - packages/git/rust/tests/inspect.rs
  - packages/git/rust/tests/refs_remote.rs
  - packages/git/contracts/mutation-census.v1.json
  - packages/land/rust/src/land.rs
  - packages/land/rust/tests/land.rs
  - apps/fgos/src/wiring/land.rs
  - apps/fgos/src/wiring/land/refusal.rs
  - apps/fgos/src/wiring/session_write_publish.rs
  - apps/fgos/tests/backlog_checkpoint.rs
  - apps/fgos/tests/supervision_verbs.rs
  - packages/host-runtime/contracts/command-manifest.json
  - docs/platform/land/spec.md
  - docs/platform/git/spec.md
  - domains/coding/AGENTS.md
  - core/skills/fgos-lead/SKILL.md
  - .agents/skills/fgos-lead/**
  - .claude/skills/fgos-lead/**
  - plugins/fgOS/skills/fgos-lead/**
  - changelog.d/261224-0738-land-refuses-second-plan-branch.md
  - plans/261224-0738-land-refuses-second-plan-branch/**
  - domains/coding/skills/fgos-coding-delivering/references/land-refusals.md
  - .agents/skills/fgos-coding-delivering/references/land-refusals.md
  - plugins/fgOS/skills/fgos-coding-delivering/references/land-refusals.md
source:
  - p-z6zpggduby
created: 2026-12-24
---

# A land is refused by name while another origin branch of the same plan holds unlanded commits

## Outcome

When a plan's branch is landed and origin holds commits of the same plan that reached neither the target nor the
landing branch, `fgos land` refuses before it merges anything. The commits may sit on another branch of the plan, or on
origin's copy of the landing branch, pushed by someone else. The refusal names the branch, its tip and how many commits
are missing. Today such a land goes through and the other branch's work is left behind with no word. Plan
`261205-1709` was implemented twice on two machines this way.

The second half of the row is the guard that would stop a running compile before the disk is full. It is recorded as
removed for lands, with the row that carries what is left of it.

## Acceptance criteria

1. [core] A branch land that serves a plan refuses `land-sibling-unlanded` when an origin branch serving the same plan
   holds a non-merge commit that is, by identity or by equal patch, on neither the target nor the landing branch.
   Origin's copy of the landing branch counts too. The detail names each such branch, its tip and its count; origin's
   target does not move and the consent step is not asked. Proof:
   `a_branch_land_refuses_by_name_while_a_sibling_branch_on_the_remote_holds_unlanded_commits` in
   `packages/land/rust/tests/land.rs`, with one case for another branch and one for the landing branch's own name at a
   tip this checkout never saw; that case leaves the tracking ref as it was.
2. [core] The same land goes through when every commit of the sibling is on the target or in the landing branch, each
   judged by itself, also after a rebase that changed their ids; when the sibling was merged into the landing branch;
   and when the other origin branch does not serve the plan. Proof:
   `a_sibling_whose_commits_are_landed_merged_or_equal_by_patch_does_not_refuse` in the same file, with one case where
   one commit is on the target only and another in the landing branch only.
3. [core] The host ties branch names to a plan with the existing `land_plan` and no second rule. Proof:
   `a_plan_branch_land_names_the_other_origin_branch_of_its_plan` in `apps/fgos/tests/supervision_verbs.rs`: with
   `demo/plan` landing, an unlanded `demo/plan-2` on origin refuses, and an unlanded `scratch/x` alone does not.
4. [core] `docs/platform/land/spec.md` states the check in its flow, the code in its refusal table and the decision in
   its history; `core/skills/fgos-lead/SKILL.md` tells a lead what to do on the code; `domains/coding/AGENTS.md` says
   that a branch refreshed after such a merge takes the target by merge, not by rebase.
5. [core] The decision history of `docs/platform/land/spec.md` records the capacity floor growth guard as removed for
   lands: a land has run no command since 2026-12-16, so nothing grows during one. It names row `p-hpxdx4w2rf` as the
   holder of the run-time guard for test runs and the release check.

## Non-goals

- Tying a branch to a plan by its content. See Design.
- `land --paths`, which commits files of the main checkout and serves no branch.
- Deleting or renaming a branch on origin, or a flag that skips the check.
- The start of a plan: `held-lead`, `held-other-machine` and the claim on origin already refuse a second lead.
- The host steps of `261208-1153-land-gate-blockers-group1` that have no done record. The row keeps them as named debt
  outside its Done when.
- A disk guard for compiles of heads and worker seats. Their start gate, budgets and the keeper's sweep stay as they
  are.

## Authority map

| New thing | Model row | Note |
|---|---|---|
| Refuse a land while a sibling branch on the remote holds unlanded commits | `land` | at: packages/land/rust/src/land.rs |
| Tell the land which branch names serve the same plan | `land` | reuses `land_plan`; at: apps/fgos/src/wiring/land.rs |
| Name the commits of a head with no equal patch on an upstream | `git` | the existing count becomes the length of this list; at: packages/git/rust/src/inspect.rs |
| List the branches a remote holds, with their tips | `git` | extends the Remote port next to `inspect_remote`, one advertisement reader; at: packages/git/rust/src/remote.rs |

## Design

**What existed.** The first plan left this out because a branch name could not be derived from a plan. Since then
`plan-contract.md` fixed the names (`<plan slug>/plan`, `<plan slug>/p<NN>`), and `land_plan` in
`apps/fgos/src/wiring/land.rs` reads a plan from a branch name. On 2026-12-21 lands also began to refuse `claim-lost`
when another machine holds the plan's claim (`120e47fda0`). What stays open is a second branch of the plan on origin,
whoever holds the claim.

**Where the check sits.** In the land crate, in the first attempt of a branch land, after the target was fetched and
after the early refusals, before consent, so nobody is asked to approve a land that will be refused. The crate knows no
plans: `LandPorts` gains one optional port that answers whether a branch name is a sibling, and the host fills it from
`land_plan`. No port, or a land that serves no plan, asks nothing and makes no network call.

**What counts.** The land lists origin's branches in one read-only call and keeps the siblings. It fetches the tips of
the other branches into their tracking refs through the existing `fetch_refs`. A commit is missing when it is unmatched
against the target and also unmatched against the landing branch, so the answer is per commit, not per branch. The
existing count takes one upstream and returns a number, so it becomes the length of a list of commits. A list or a
fetch that fails refuses with Git's own code, as the target's fetch just before it does.

**The landing branch's own name** is judged without a fetch. `fgos plan-branch-push` uses the tracking ref as the tip
the lead last saw; a land that moved that ref would let the next push overwrite another writer's commits. When origin's
tip is a commit this checkout does not hold, somebody else pushed it, and the land refuses. When it is held, it is
judged like any sibling. A lead that rebased and did not push yet pushes first, with `fgos plan-branch-push`.

**The way out**, named in the refusal: merge the other branch into the landing branch. A lead does it with
`fgos run --sync origin/<branch>`. When that work is superseded, the next unit restores the landing branch's content, so
the history shows that it was seen and set aside. The merge is made after the last refresh against the target, because
a rebase drops merge commits, and because merging a branch with a newer base into a stale one would hide target changes
from the overlap check. When the target moves again after that merge, the branch takes the target by merge.

**Alternatives rejected.**
- By content, any branch whose commits touch `plans/<dir>/`: the land would have to fetch every branch of origin, and
  throwaway branches would block a plan. Four such branches (`scratch/win-p02-7`, `scratch/win-p02-8`,
  `scratch/win-p07d-1`, `stabilize-green`), since deleted on origin, still hold 1 to 5 commits off main that match
  nothing. Origin today has two branches that match by content, and neither would refuse. It would also still miss a
  branch that changes only code.
- From tracking refs only, with no network call: a branch pushed by another machine and not yet fetched is missed, and
  that is the case the row is about.
- A flag naming the superseded branch: a new grant and a new way past a gate, where a merge already records the same.

## Phases

| id | title | depends-on | footprint | wave | status |
|---|---|---|---|---|---|
| 1 | [Refuse a land with an unlanded sibling branch](phase-01-refuse-unlanded-sibling-branch.md) | - | packages/git/rust/src/remote.rs, packages/git/rust/src/inspect.rs, packages/git/rust/tests/inspect.rs, packages/git/rust/tests/refs_remote.rs, packages/git/contracts/mutation-census.v1.json, packages/land/rust/src/land.rs, packages/land/rust/tests/land.rs, apps/fgos/src/wiring/land.rs, apps/fgos/src/wiring/land/refusal.rs, apps/fgos/src/wiring/session_write_publish.rs, apps/fgos/tests/backlog_checkpoint.rs, apps/fgos/tests/supervision_verbs.rs, packages/host-runtime/contracts/command-manifest.json, docs/platform/land/spec.md, docs/platform/git/spec.md, domains/coding/AGENTS.md, core/skills/fgos-lead/SKILL.md, .agents/skills/fgos-lead/**, .claude/skills/fgos-lead/**, plugins/fgOS/skills/fgos-lead/**, changelog.d/261224-0738-land-refuses-second-plan-branch.md, `domains/coding/skills/fgos-coding-delivering/references/land-refusals.md`, `.agents/skills/fgos-coding-delivering/references/land-refusals.md`, `plugins/fgOS/skills/fgos-coding-delivering/references/land-refusals.md` | 1 | running |

## Unattended run

### Host steps
| step | argv | executor |
|---|---|---|
| closing gate on the plan's own change | fgos release check --worktree <path> | lead |
| land the branch | fgos land <branch> | lead |

### Cleanup
Standing rule.

### Beyond the rule
| item | question |
|---|---|
| The row asks to refuse when another origin branch "carries commits of the same plan". The plan ties a branch to a plan by its name only, so a branch named freely, as `stabilize-install/a3` was in the incident behind the row, is not seen. | q-2tmb4tsbdu |
| The check is silent when the plan cannot be told from the branch name: the plan is not marked running, two running plans share the slug, or the work-item record cannot be read. | q-2tmb4tsbdu |
| Work that exists only inside a merge commit of the other branch is not counted. | q-2tmb4tsbdu |
| The row asks that the capacity floor growth guard be made or recorded as removed. It is recorded as removed. Test runs and the release check keep it as row `p-hpxdx4w2rf`; compiles of heads and worker seats keep only their start gate, budgets and the keeper's sweep. | q-2tmb4tsbdu |

### Split
One phase and one land: the port, the check and the host's answer do not work apart, and one revert undoes them.

## Owner questions

- `q-2tmb4tsbdu` (approve-end-state), answered `Approve` by the owner on 2026-12-24: "Duyệt kế hoạch: từ chối đưa
  code lên main khi origin còn phần việc bị sót của cùng kế hoạch?" The four rows of Beyond the rule were named in it.
- `q-wg2qynlslh` (execute), answered `Approve` by the owner on 2026-12-24: at most 16 dispatches, 6 of them writing, in two
  cases of 8. The second case opens only when the first is used up and a fix is still needed, or a change on main must
  be merged in. Past that, stop and ask again.

## Reality check

Reader: a fresh agent started for this check, which did not write the plan and wrote no repository file. It read the
draft from the working tree, because the land was held by the machine's free-disk floor. The changes below were made
after its reading and were not read again.
Worst case: a second branch with a free name is let through with no word, as `stabilize-install/a3` would be. The other
way, a leftover branch whose patches changed blocks a plan's land until it is merged. No live origin branch would do
that today: four match a plan by name, and all four have 0 unmatched commits.
Not checked: no test was run, so the findings on split commits and merge commits come from reading; land records of
other machines; whether a confined lead's grants allow `--sync origin/<branch>`.

| finding | disposition |
|---|---|
| Origin's copy of the landing branch was excluded, though two machines on one plan would both use that name | accepted: it counts now, and is judged without a fetch so the push lease keeps its meaning |
| Commits split between target and landing branch gave a false refusal | accepted: judged per commit; `inspect.rs` and its test added to the footprint |
| The check is silent when the plan is not running, the slug is shared or the record is unreadable | accepted: listed under Beyond the rule |
| "Never rebase after the merge" conflicts with the coding doctrine | accepted: `domains/coding/AGENTS.md` added, one sentence |
| The branches named against matching by content are no longer on origin | accepted: evidence corrected; the choice stays, for the cost and the misses it states |
| The growth guard was narrowed without telling the owner | accepted: listed under Beyond the rule |
| A merge commit's own content is not seen | accepted: criterion 1 says non-merge, and it is listed under Beyond the rule |
| One oddly named branch on origin could fail the whole list | accepted: the listing skips a name the port cannot parse |
| `land/spec.md` section 5 and the verb's description were not in the steps | accepted: both added |

## Risks and rollback

- **A false refusal blocks a plan's land.** It happens when a leftover phase branch on origin was squashed or changed
  while its conflicts were resolved, so its patches match nothing. The way out is one merge. On 2026-12-24 origin has
  one such name with commits off main (`windows-ci-green/p09`, plan done), and both its commits match by patch, so no
  land would be refused today.
- **A missed branch.** A branch pushed after the check, or named outside the convention, is not seen.
- Every plan-branch land makes one more network call, and one journalled fetch when a sibling exists.
- Plans `261224-0529-one-unreadable-cwd-warning-per-run` and `261224-0717-git-journal-drains-finished-transfers` also
  change `docs/platform/git/spec.md` and the generated census; `261223-1413-rule-homes-and-workflow-entry-point` also
  changes the skills and `domains/coding/**`, as the running plan `261223-2330-lead-verify-ticket` does for
  `domains/coding/AGENTS.md`. Whichever lands second refreshes; generated files are regenerated, never merged by hand.
- Rollback: `git revert` of the land commit. The check writes only tracking refs, which any fetch rewrites, and
  the Git journal entries of that fetch.
