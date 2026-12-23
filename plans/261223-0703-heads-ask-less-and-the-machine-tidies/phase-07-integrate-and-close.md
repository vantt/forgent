# Phase 7: Integrate and close

Capability: code:implement

## Inputs

- The plan branch with phases 1 to 6 merged. `domains/coding/AGENTS.md`, "Pre-land verification".

## Steps

1. Refresh the plan branch against main, then run the project's `verify.regenerate.run` and commit what it changed. Never
   edit a generated file by hand. If the start-context goldens changed, re-record them the way their `NOTES.md` says.
2. Add the changelog fragment: reads ask nobody, and the keeper does the cleanup.
3. Read phases 1, 3 and 6 against each other: the verbs, step names and file paths in the skills are the ones in the code.
4. Run `fgos coding verify --base main`, then the closing gate `fgos release check --worktree <path>`.
5. Write the closing report: evidence for each criterion, the outcome of phase 5, and criterion 7 as one follow-up for
   `lead:SUPERVISOR`, due one week after the release that carries the plan. Its two measures are the questions whose ref
   starts with `case:head-window-`, and the mails that ask for one of the cleanups. The full question list is too large for
   a head's relay, so the count is taken on the host.
6. Before the land, check `date -u`: the wake measure of plan `261219-2355-measure-supervisor-wakes-true-false` is open until
   2026-12-23T03:25Z and this plan changes what the keeper raises. Land after it.

## Verify

Both commands of step 4 pass, with `noNewRed` true.

## Rollback

Before the land, reset nothing: fix forward on the branch. After it, revert the land commit.
