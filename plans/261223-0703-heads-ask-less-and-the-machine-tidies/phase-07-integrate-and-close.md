# Phase 7: Integrate and close

> Last run (owner answer q-etiexpazye, A): steps 1 and 2 are done in 4cbc56d5e7, on branch
> `heads-ask-less-and-the-machine-tidies/close`, which contains the whole plan branch and is the branch that lands. What
> remains is one worker run started with `--sync main` in the `-close` worktree: check that the merged manifest has an
> `effect` on every leaf, run step 3, and leave `.fgos/instructions/effective/rules.json` equal to a fresh render. The git
> mark that hid that file from the commit is cleared there. Then the lead does steps 4 to 6.

Capability: code:implement

## Inputs

- The plan branch with phases 1 to 6 merged. `domains/coding/AGENTS.md`, "Pre-land verification".

## Steps

Steps 1 to 3 are one worker run in the phase's worktree. The lead starts it with `--sync`, so the runner merges and commits;
the worker only edits files. Steps 4 to 6 are the lead's.

1. Read phases 1, 3, 4 and 6 against each other: the verbs, step names, codes and file paths in the skills and specs are the
   ones in the code. Then close what the code review left, at the source:
   - `docs/platform/agent-confinement/spec.md` sections 3.2 and 9.3: loaded text tells confined seats to run `gh` and `ssh`;
     no actual run was measured. In `reports/research-261223-0904-git-credential-use.md`: the `ak-*` files are installed on
     the machine and ignored by git; the `gh` ruling rests on the tracked rule file.
   - `catchup-self-recovery.md` and `friction-capture.md`: `fgos friction list` finds no record from a linked worktree, so
     it runs from the main checkout, and the records are in `.data`.
   - `domains/coding/workflows/cleanup.yaml`: name `fgos keeper run` and `cleanup-kept.json` as the place the result is
     read, and let the `cleaned` evidence be that record. `domains/coding/registry.yaml` line 119 (in the footprint by a widen): the keeper does not wait
     for the lesson. Recompile `compiled.json` with `node scripts/build-domain-registry.mjs`.
2. Add the changelog fragment: reads ask nobody, and the keeper does the cleanup.
3. Last, run the project's `verify.regenerate.run`. Never edit a generated file by hand. If the start-context goldens
   changed, re-record them the way their `NOTES.md` says. A changed file outside the write scope is named in `needsWrites`.
4. Merge main once more if it moved. Run `fgos coding verify --base main` and the closing gate
   `fgos release check --worktree <path>`; the gate runs on the host. Criteria 3 and 4 rest on tests that return early in a
   cage and still say ok, and cargo hides their `skip:` line. The gate is not a cage: its run on 59549fbf80 passed
   `a_keeper_run_defaults_a_due_question_once_...` and `records_lists_every_source_...`, which had no guard there and are
   always red in a cage. So the same tests passing in the gate's log of the final tip is the proof. Compare every red test with the branch point. Criterion 5
   is proved by the text itself: the search of phase 6 on the final tree.
5. Write the closing report: evidence for each criterion, the outcome of phase 5, and criterion 7 as one follow-up for
   `lead:SUPERVISOR`, due one week after the release that carries the plan. Its two measures are the questions whose ref
   starts with `case:head-window-`, and the mails that ask for one of the cleanups. The full question list is too large for
   a head's relay, so the count is taken on the host. Ask the secretary for rows: the debt of phase 5; the retirement of
   `catchup-self-recovery.md`, which describes the removed verbs `fgos catchup` and `fgos approve`; and row `p-7pgk2ppji2`,
   which the keeper's case step may already answer.
6. Before the land, check `date -u`: the wake measure of plan `261219-2355-measure-supervisor-wakes-true-false` is open until
   2026-12-23T03:25Z and this plan changes what the keeper raises. Land after it.

## Verify

The gate of step 4 has `noNewRed` true, or each red test it calls introduced is shown red without this plan too.

## Rollback

Before the land, reset nothing: fix forward on the branch. After it, revert the land commit.
