# Phase 1: Run the proofs and record them

Capability: code:test. Implements D1 to D3 of
`plans/discussions/ds-3lyloqtojo-discover-p-3wx2u7adyr/DISCUSSION.md`.

## Inputs

- `plan.md` of this directory: Acceptance criteria and Facts.
- `proof/run-claim-line-proofs.sh`: runs the three proofs on one tree and says `proven` or `not proven` with the reason.

## Files

- `plans/261226-1419-plan-guard-claim-line-proof/reports/claim-line-proofs.txt` (new): the script's output, written in
  the main checkout and landed by the supervisor
- `plans/261226-1419-plan-guard-claim-line-proof/reports/claim-line-proof.md` (new), written by the lead on the plan branch
- the script, only when a test was renamed

## Steps

1. Ask the supervisor once to run the proofs. It uses its own shell, never `fgos run` (a worker is under the gate,
   where the first proof skips):

   ```bash
   fgos supervisor raise --kind coordination-chore --ref plan:261226-1419-plan-guard-claim-line-proof \
     --reason "run the command block of step 2 in plans/261226-1419-plan-guard-claim-line-proof/phase-01-run-and-record.md yourself, from the main checkout, not through fgos run; one build and three tests, a few minutes. It lands its result in that plan's reports/. Keep this event open until the result is landed; if your sandbox refuses any part, pass the same block to lead:SUPERVISOR"
   ```

2. The supervisor's block, from the main checkout:

   ```bash
   dir=plans/261226-1419-plan-guard-claim-line-proof
   mkdir -p "$dir/reports" && rm -f "$dir/reports/claim-line-proofs.txt" &&
     bash "$dir/proof/run-claim-line-proofs.sh" > "$dir/reports/claim-line-proofs.txt" 2>&1
   tail -1 "$dir/reports/claim-line-proofs.txt"
   fgos land --paths "$dir/reports/claim-line-proofs.txt" --message "docs(plan): output of the claim-line proofs on branch lands"
   ```

   `a proof skipped itself` means that session is under the gate: pass the block to `lead:SUPERVISOR`.
3. In the plan worktree, merge `origin/main` and read the output file whole. `RESULT: proven` is needed. When a test was
   renamed, name the one that now proves the behaviour, correct the script, land it and ask again, at most once.
4. If a proof is red, change no code: record it in the report, leave the row open, and raise `coordination-help`.
5. Otherwise write the report, at most 30 lines: the commit tested, the three result lines, one line per criterion.
6. Commit, run the pre-land verify and `fgos land` of the plan branch, then set the phase and the plan `done`. The next
   checkpoint closes the row.

## Verify

From the plan worktree, after the merge of step 3:

```bash
[ "$(tail -1 plans/261226-1419-plan-guard-claim-line-proof/reports/claim-line-proofs.txt)" = "RESULT: proven" ]
```

Pass: exit 0. No test is affected: the change is evidence and one report.

## Rollback

`git revert` of the land commits.
