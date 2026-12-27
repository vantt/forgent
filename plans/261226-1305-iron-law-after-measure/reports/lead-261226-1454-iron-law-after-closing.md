# Closing report: what 80 commits after the Iron Law refusal showed

Plan `261226-1305-iron-law-after-measure`, row `p-cxqcfeuzog`. The result is
`plans/261218-1217-iron-law-refusal-from-facts/reports/measure-261226-1305-iron-law-after.md`.

## Outcome

- 0 of the 80 commits were refused `iron-law-unacknowledged`, from the records of both machines. 1 of 80 touches the
  former class (1.2 percent).
- Merge consent was left as it was: same class, same paths, `risk: high`; only Iron Law lines were removed.
- 15 phases read. Of the 11 hand-back notes, 1 holds both a failing line from before and a passing line from after.

## Weak point the plan did not foresee

The plan went to fg-server because the only class commit, `326eaa4931`, was landed there. That land does not prove the
removal: fg-server had no installed release without the refusal code until 2026-12-20T04:14:16Z, after the window, and
the release that made the land is not on record. So the 0 of 80 holds, but no land inside the window is known to have
exercised the removal on a class change. Three later lands on fg-server did (`d846bde21f`, `f550e5d586`,
`b43b69343e`): class changes, exit 0, by releases whose binary lacks the code. They are what supports the conclusion.

## Criteria

| # | Mark | Evidence |
|---|---|---|
| 1 | core | the report names the window, how the start was found, the class share and the refusal share, from both machines |
| 2 | core | the report's merge-consent section, read from the removal's diff |
| 3 | core | the report's phase table; the lead checked all 12 quoted lines against their source files |
| 4 | core | no refusal by a release without the code, and fg-server's records exist, so the row's Done when is met |

## How it ran

- Case `wf-run-1798271155624-0c7796ad` (phase): plan check pass, report written (`bf9545850d`), independent review pass
  with no findings. Case `wf-run-1798271527705-cab59705` (plan branch): plan check pass, syncs.
- Neither case reached `child-verified`, so `workflow gate` was refused `entry-milestone-unmet`: a lead's door does not
  forward a unit's verify command. `fgos coding verify` could not run either, in the phase worktree (`no project here`)
  or the plan-branch worktree (its `.fgos/installation` link counts as dirty): known fault, row `p-w3ix3kxwki`. Its
  checks were run one by one instead; their results are in the land note.

## Debt and follow-up

None on a criterion. Eight phases whose notes came after the activation changed behaviour and lack the pair of lines;
the plan's step 8 sends that count to the secretary, who decides whether it becomes work.
