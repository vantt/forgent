# Phase 1: Run the proof and note the evidence

Capability: `code:test`. Decisions: D1 to D6 of `ds-2267oujkhe`.

## Inputs

- `proof/run-live-proof.sh` and `proof/valid-plan.md` of this plan. Read both before asking anyone to run them.
- The row: `plans/backlog/p-wqbu2peb7d-*.md`.

## Files it may write

- `plans/261226-1019-ready-refuses-broken-plan-live-proof/**`. The secretary adds one line to the row file.

## Steps

1. Lead: check that this plan is on `origin/main` and in the main checkout, and that no `plans/scratch-live-proof-*`
   exists.
2. Lead: mail the secretary the two commands of steps 3 and 4 and why they must be hers: a planner or shaper is stopped
   by another check first. Then end the turn; her answer wakes the lead. With no live secretary, raise
   `fgos supervisor raise --kind coordination-help --ref plan:261226-1019-ready-refuses-broken-plan-live-proof
   --reason "the live proof needs the secretary"`.
3. Secretary, in the main checkout, on a machine with an activated release, with no `fgos backlog checkpoint` of hers
   running or started until the script ends:

   ```bash
   P=plans/261226-1019-ready-refuses-broken-plan-live-proof
   mkdir -p "$P/reports"
   bash "$P/proof/run-live-proof.sh" > "$P/reports/live-proof.txt" 2>&1; tail -n 1 "$P/reports/live-proof.txt"
   ```

4. Secretary, only when the last line is `RESULT: proven`: add one line at the bottom of the row file with
   `fgos session write <row file> --line "<text>" --at bottom`. The text starts with `Live proof YYYY-MM-DD:` and gives the
   release digest, the refusal code, the rule it named, and the path `reports/live-proof.txt` of this plan. Then answer the lead by mail.
5. Lead: read the whole report, not the last line only, and run the verify below.
6. Lead: write the closing report in `reports/`, land the plan directory, and run the verify again: the land brings
   `origin/main` up to date. On `PASS`, set phase 1 and then the plan `done` (the two argv are in Host steps). The next
   `fgos backlog checkpoint` of the supervisor or the secretary closes the row; the lead does not run one.

## Verify

```bash
P=plans/261226-1019-ready-refuses-broken-plan-live-proof
R="$P/reports/live-proof.txt"
tail -n 1 "$R" | grep -qx 'RESULT: proven' &&
  grep -qx 'persona: secretary' "$R" &&
  grep -q 'plan-contract-failed.*blockedBy' "$R" &&
  grep -qx 'withdrawn: plan:scratch-live-proof-valid' "$R" &&
  grep -qE '^Live proof [0-9]{4}-[0-9]{2}-[0-9]{2}:.*reports/live-proof\.txt' plans/backlog/p-wqbu2peb7d-*.md &&
  ! ls -d plans/scratch-live-proof-* 2>/dev/null &&
  ! git ls-tree --name-only origin/main plans/ | grep scratch-live-proof &&
  fgos coding plan check "$P" --as ready && echo PASS
```

Pass: it prints `PASS`.

## If it does not pass

- `RESULT: not proven`: the `FAILED:` line names the step. `run it as the secretary` means the wrong persona
  ran it. If the broken plan was accepted, or the valid one refused, open a bug row with the output; do not repair it here.
- The script was killed hard: remove `plans/scratch-live-proof-broken/plan.md` and `plans/scratch-live-proof-valid/plan.md`
  with their two directories, then, if the report shows the valid plan was sent, `fgos backlog set plan:scratch-live-proof-valid --status withdrawn`.
- A scratch plan is on main: remove it there with a land of that one path, and say so in the closing report.

## Rollback

`git revert` of the land commit.
