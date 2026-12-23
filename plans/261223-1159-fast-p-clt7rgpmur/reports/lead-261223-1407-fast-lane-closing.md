# Closing report: p-clt7rgpmur, two tests past their 60 s limits

Date: 2026-12-23. Reviewed and tested tip: `579fd7e71b` (change commit `fb5277f91f`, main `10edb0c67c` merged in).
Changed: `test/rust-host/help-routes.test.mjs`, `test/run-supervisor/terminal-fallback.test.mjs`. No limit and no
assertion changed.

## What changed

- **Dev-door help case.** The stub cargo links its outputs, and its host is a small script that runs the real host. The
  60 s spawn no longer copies about 1.8 GB. Cause and measurements: `../cause.md`.
- **Fallback cases.** The test waits for each candidate's launch, 60 s each, before the 60 s wait for the brief. Before,
  one 60 s wait covered every launch.

## Evidence

Release check `c-23339-1798005960278` ran on the tip, then on the branch point (the old files, told apart by the line
numbers in its stack traces). First run of each:

| Case | This branch | Branch point |
|---|---|---|
| dev-door help | pass, 6.0 s | **fail at 60 s** |
| three candidates | pass, 11.5 s, not skipped | **fail at 60 s** |
| the other six pane cases | pass, 3.8 to 31.2 s | pass, 23.5 to 61.0 s |

The two columns are not like for like: the branch pass ran 18 test files, the branch-point pass ran 177, so the load
differed. Run again with only the two files, the old versions took 40.2 s (dev door) and 12.6 s (three candidates). So:

- The dev-door gain is measured (also 60.2 s to 3.4 s under equal load in `../cause.md`).
- The three-candidate case is not faster. It has more room: 60 s per launch. That it holds under full-suite load follows
  from the design and has not been observed.

Pre-land verification on the tip: plan check, authority, citations and formatting pass; affected tests 179 pass, 0 fail,
7 skipped (the pane cases, which ran in the release check). `fgos coding verify` exited 2 only because the lead's cage
cannot write its evidence file. `test/scripts/run-tests.test.mjs` was deferred and was not run on this branch.

## The release check was red

Its answer is `noNewRed: false`, with three help cases labelled `introduced`. They are not caused by this change:

- The host binary they ran lacks the `workType` help text that commit `4af4d92e1a` put in the manifest before the branch
  point. The binary was older than the source.
- `scripts/run-tests.mjs` builds release binaries only when a selected test file reads `releaseOutputDir`. The affected
  run selected none, so it built only `dev`; `help-routes` packaged the release binary left in the shared target. The
  branch-point pass was a full run and did build release, which is why the label says `introduced`.
- With a fresh release build, all 8 help cases pass with this change.

A fast plan does not use this check as a gate. Raised for an owner: event `1b20fe2dfa40820f`.

## Limits and follow-ups

1. **Accepted limit.** One launch slower than 60 s still fails a fallback case.
2. **Live proof.** The row also asks that a real release run on fg-server passes both tests and reaches `released`, or
   fails for another named reason. Owner: supervisor. Due: 24 hours after the release carrying this plan is activated.
   The secretary opens the row.
3. **Test runner gap.** The missing release build above needs a backlog row and an owner.

## Units

Case `wf-run-1798002685938-4a19c94e`: clarity judge clear; validation passed on its second run; implementation passed;
the independent diff review found nothing blocking. The sync unit's ticket (`c-22630-1798005908929`) ended failed,
`verdict-inconclusive`, because there was nothing to edit; the merge it made was checked in git and is clean.
