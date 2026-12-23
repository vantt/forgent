# Land refusals

A refused land changes no branch for you. Refusals of runs, locks and widens are in `fgos-workflow`, "Leading a plan".

| Code | Do |
|---|---|
| `land-outside-footprint` | the branch changed a path outside the footprint: fix the branch; if the path is needed to meet the plan's acceptance, widen it with `fgos supervisor widen`, never ask the owner for it |
| `land-conflict-aborted` | the land door did not take the branch because the target moved and the branch no longer applies cleanly. Bring the branch up to the target and redo the verification exactly as the domain doctrine says, as a unit in the phase worktree: `fgos run "<bring this phase branch up to the target and re-verify per the domain doctrine; the phase file>" --sync <trunk> --writes <the phase's footprint paths> --worktree <path> --case <caseId> --activity <an eligible fix activity>` (a run always takes one prompt and, when it writes, a case); the conflicted paths join the worker's scope. Read the ticket with `fgos request result <id> --wait 110`, then land again. After two refusals of this code on one branch raise `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "land-conflict-aborted twice: <paths>"`. On a generated file: take the target's copy, regenerate, commit, land again |
| `land-base-overlap` | the target changed, since the branch's base, a path the branch also changed (the detail names the paths and the target's commits); nothing was pushed. Bring the branch up and re-verify as a unit as for `land-conflict-aborted`, then land again. After two refusals of this code on one branch raise `fgos supervisor raise --kind coordination-help --ref plan:<dir> --reason "land-base-overlap twice: <paths>"` |
| `land-recovery-required` | raise it for the supervisor, which holds `fgos git recover` |
