# Phase 3: Integrate, land, close

Capability: `code:implement`. Criteria: all.

## Inputs

`plan.md`; the merged branches of phases 1 and 2 on `on-demand-observer/plan`; `observer-clock.patch.yaml` in this directory.

## Files

This plan's directory. `.fgos/config.yaml` is the owner's step in the main checkout, never on the branch.

## Steps

1. Merge main into the plan branch; run `npm run build:skills` again; both neighbours of `plan.md` edit the same files, so read the
   conflicts by hand.
2. On the merged tree compare the commands the skill names with the cases of the observer's permission test; a command without a case is a defect.
   `can-i` is no proof here: inside a head it answers for the caller's own persona.
3. Run the pre-land verify, then land the plan branch.
4. Read `fgos scheduler jobs --json`. If `observer-clock` is not there, the closing report and the follow-up row say that the owner's two commands
   (`plan.md`, Host steps) are still to run. The patch writes the whole `scheduler.jobs` list: if main has a row the patch file lacks, copy it into the
   file and land the plan directory first.
5. Closing report. Criterion 9 goes to one follow-up row (`fgos backlog add`), waiting on `owner:supervisor`, due 24 hours after the release
   that carries this plan is activated, with this procedure as its text:
   - `fgos scheduler jobs --json` lists `observer-clock` at 900 s.
   - `fgos session start observer --name forgent`, a scope and an end; let it be woken twice; stop it once in the middle
     (`fgos session stop observer --name forgent --reason "live proof"`) and start it again: the same ledger goes on; let it end by itself and land its report.
   - The grave matter: a real one if it comes; else the scope says beforehand that one named harmless event counts as grave for this proof.
   - The other CLI: two wakes in a row on a Codex or pi seat. When the first watch sat on Claude Code, a plain session outside a sandbox does this in a
     scratch project whose `runner.personas.observer.prefer` names only that CLI and which has the clock row; this project's config is not touched.
   - Criterion 10: note the tokens and wakes, or that they could not be read.
6. Set the plan `done`. The source row closes with it: criterion 9 lives on in the follow-up row.

## Verification

`fgos coding verify --base main --worktree <plan-branch worktree>` answers `passed`, and the branch is on main.

## Rollback

`plan.md`, Risks and rollback.
