# Phase 3: Integrate, land, set the clock, close

Capability: `code:implement`. Criteria: all.

## Inputs

`plan.md`; the merged branches of phases 1 and 2 on `on-demand-observer/plan`; `observer-clock.patch.yaml` in this directory.

## Files

This plan's directory. `.fgos/config.yaml` is written by the supervisor's host step in the main checkout, never on the branch.

## Steps

1. Merge main into the plan branch; run `npm run build:skills` again; both neighbours of `plan.md` edit the same files, so read the
   conflicts by hand.
2. On the merged tree check each verb the skill names with `FGOS_HEAD_PERSONA=observer npm run fgos:dev -- can-i <verb>`; a verb that answers
   `ask` or `deny` and that the skill tells the observer to run is a defect.
3. Run the pre-land verify, then land the plan branch.
4. Before the config step compare `scheduler.jobs` on main with the patch file: the patch writes the whole list, so a row added since is copied
   into it first. Then ask the supervisor for the two config steps with
   `fgos supervisor raise --kind coordination-chore --ref plan:261229-1144-on-demand-observer`, naming both argvs. Afterwards
   `fgos scheduler jobs --json` lists `observer-clock` with 900 s.
5. Closing report. Criterion 9 goes to one follow-up row (`fgos backlog add`), waiting on `owner:supervisor`, due 24 hours after the release
   that carries this plan is activated, with this procedure as its text:
   - `fgos session start observer --name watch`, a scope and an end; let it be woken twice; `fgos session stop observer --name watch
     --reason "live proof"` once in the middle and start it again: the same ledger goes on; let it end by itself and land its report.
   - The grave matter: use a real one if it comes; else the scope mail says that one named harmless event counts as grave for this proof.
   - The other CLI: if the watch above sat on a seat that is not Claude Code, two wakes in a row there are the proof. Else, in a quiet minute, `fgos
     config patch` sets `runner.capabilities.execute.prefer` to one other pane CLI, the observer is started, and the old list is patched back at
     once; a seat is chosen only at start. Say in the row which CLI it was.
   - Criterion 10: note the tokens and wakes, or that they could not be read.
6. Set the plan `done`. The source row closes with it: criterion 9 lives on in the follow-up row.

## Verification

`fgos coding verify --base main --worktree <plan-branch worktree>` answers `passed`; after the land `fgos scheduler jobs --json` as in step 4.

## Rollback

`plan.md`, Risks and rollback.
