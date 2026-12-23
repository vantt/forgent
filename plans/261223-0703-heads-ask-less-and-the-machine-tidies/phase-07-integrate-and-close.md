# Phase 7: Integrate and close

Capability: code:implement

## Inputs

- The plan branch with phases 1 to 6 merged. `domains/coding/AGENTS.md`, "Pre-land verification".

## Steps

1. Refresh the plan branch against main, then run the project's `verify.regenerate.run` and commit what it changed. Never
   edit a generated file by hand. If the start-context goldens changed, re-record them the way their `NOTES.md` says.
   Do step 3 first, so one regeneration covers it. The command may write any file in `verify.regenerate.files`; only the
   ones it really changes are committed, and one outside this plan's footprint is widened first. `compiled.json` comes from
   `npm run build:domains`.
2. Add the changelog fragment: reads ask nobody, and the keeper does the cleanup.
3. Read phases 1, 3 and 6 against each other: the verbs, step names and file paths in the skills are the ones in the code.
   Then close what the code review left, edited at the source before regenerating:
   - `docs/platform/agent-confinement/spec.md` sections 3.2 and 9.3: loaded text tells confined seats to run `gh` and `ssh`;
     no actual run was measured. In `reports/research-261223-0904-git-credential-use.md`: the `ak-*` files are installed on
     the machine and ignored by git; the `gh` ruling rests on the tracked rule file.
   - `catchup-self-recovery.md` and `friction-capture.md`: `fgos friction list` finds no record from a linked worktree, so
     it runs from the main checkout, and the records are in `.data`.
   - `domains/coding/workflows/cleanup.yaml`: name `fgos keeper run` and `cleanup-kept.json` as the place the result is
     read, and let the `cleaned` evidence be that record. `domains/coding/registry.yaml` line 119: the keeper does not wait
     for the lesson. Recompile `compiled.json`.
4. Run `fgos coding verify --base main`, then the closing gate `fgos release check --worktree <path>`.
5. Write the closing report: evidence for each criterion, the outcome of phase 5, and criterion 7 as one follow-up for
   `lead:SUPERVISOR`, due one week after the release that carries the plan. Its two measures are the questions whose ref
   starts with `case:head-window-`, and the mails that ask for one of the cleanups. The full question list is too large for
   a head's relay, so the count is taken on the host. Ask the secretary for rows: the debt of phase 5; the retirement of
   `catchup-self-recovery.md`, which describes the removed verbs `fgos catchup` and `fgos approve`; and row `p-7pgk2ppji2`,
   which the keeper's case step may already answer.
6. Before the land, check `date -u`: the wake measure of plan `261219-2355-measure-supervisor-wakes-true-false` is open until
   2026-12-23T03:25Z and this plan changes what the keeper raises. Land after it.

## Verify

Both commands of step 4 pass, with `noNewRed` true.

## Rollback

Before the land, reset nothing: fix forward on the branch. After it, revert the land commit.
