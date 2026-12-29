# Land refusals

A refused land changes no branch for you. Refusals of runs, locks and widens are in `fgos-workflow`, "Leading a plan".

| Code | Do |
|---|---|
| `land-outside-footprint` | the branch changed a path outside the footprint: fix the branch; if the path is needed to meet the plan's acceptance, widen it with `fgos supervisor widen`, never ask the owner for it |
| `land-conflict-aborted` | the land door did not take the branch because the target moved and the branch no longer applies cleanly. Sync `origin/<target>` in the plan-branch worktree (`SKILL.md`, "Bringing branches together"; the worker it starts resolves the conflict), redo the pre-land verification exactly as the domain doctrine says, then land again. After two refusals of this code on one branch raise `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "land-conflict-aborted twice: <paths>"`. On a generated file: regenerate after the sync, commit, land again |
| `land-base-overlap` | the target changed, since the branch's base, a path the branch also changed (the detail names the paths and the target's commits); nothing was pushed. Sync and re-verify as for `land-conflict-aborted`, then land again. After two refusals of this code on one branch raise `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "land-base-overlap twice: <paths>"` |
| `land-sibling-unlanded` | another origin branch of the plan, or origin's copy of the landing branch, holds commits that are on neither the target nor the landing branch (the detail names each branch, its tip and its count); nothing was merged. After the last refresh against the target, merge the named branch into the plan branch with `fgos run --sync origin/<branch>` in the plan-branch worktree (keep the plan branch's content where the other work is superseded), never rebase after that merge, verify, land again. For the landing branch's own name, publish with `fgos plan-branch-push` when origin's tip is an older one of yours, else fetch and take the other writer's commits in. After two refusals of this code on one branch raise `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "land-sibling-unlanded twice: <branches>"` |
| `land-recovery-required` | raise it for the supervisor, which holds `fgos git recover` |

A delivered land that answers with a `checkoutWarning` is not a refusal: the work is on origin. Do not land again; raise it to the supervisor, which holds `fgos git recover` and the catch-up (`fgos land --catch-up`).
