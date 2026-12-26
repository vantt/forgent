# Phase 1: Run the proof on fg-server

Capability: code:test. Implements D1 to D3 of
`plans/discussions/ds-zculiseayr-discover-p-fwcs5dcqre/DISCUSSION.md`.

## Inputs

- `plan.md` of this directory: Acceptance criteria, Approach and Facts.
- `proof/induce-land-timeout.sh`, `proof/check-refusal-evidence.py`, `proof/read-land-timeouts.py`.
- `reports/records-fg-server2.txt`: the reading of fg-server2, done.

## Files

- `plans/261226-1335-land-refusal-names-step-live-proof/reports/induced-timeout.txt` (new)
- `plans/261226-1335-land-refusal-names-step-live-proof/reports/records-fg-server.txt` (new)
- the proof scripts, only when the throwaway project needs a correction (step 4)

## Steps

1. Check that `fgos identity machine` prints the id `fg-server-sqs7es`. On any other machine stop and raise
   `coordination-help` for this plan with the reason "this plan must run on fg-server".
2. Ask the supervisor once to run both scripts. It runs them from the main checkout, in its own shell, never through
   `fgos run` (a worker is under the gate, where the first script stops):

   ```bash
   fgos supervisor raise --kind coordination-chore --ref plan:261226-1335-land-refusal-names-step-live-proof \
     --reason "run the two commands of step 3 in plans/261226-1335-land-refusal-names-step-live-proof/phase-01-run-the-proof.md yourself, from the main checkout; about 2 minutes; approved in the plan's approval question"
   ```

3. The supervisor's two commands:

   ```bash
   dir=plans/261226-1335-land-refusal-names-step-live-proof
   python3 "$dir/proof/read-land-timeouts.py" "$PWD" > "$dir/reports/records-fg-server.txt"
   bash "$dir/proof/induce-land-timeout.sh" "$PWD" > "$dir/reports/induced-timeout.txt" 2>&1; tail -1 "$dir/reports/induced-timeout.txt"
   ```

   When its sandbox refuses the second one, it passes the same command to the unconfined `lead:SUPERVISOR` session of
   fg-server, as its guide says for work its confinement refuses.
4. Read `induced-timeout.txt` whole. `RESULT: proven` is enough only when the control land landed and the three
   sections show what criterion 1 says. If the control land failed, the throwaway project lacks something: correct the
   script, land it and ask again, at most twice. If the control landed and the evidence is missing, the behaviour is
   wrong: go to step 6.
5. Read `records-fg-server.txt`. For each record that does not name a step and a Git command, compare its time with the
   activations listed: made while an "old refusal" release was active, it does not count, and the report says so; made
   under a "names step and command" release, go to step 6. The `covered:` line must say at least 7 days. A pending-chain record is judged the same way.
6. If a criterion is not met: land what was found, leave the plan running and the row open, change no product code,
   open a bug row with `fgos backlog add` and raise `coordination-help`.
7. Otherwise run `fgos land --paths "plans/261226-1335-land-refusal-names-step-live-proof/**"`, run Verify, and set the phase and then the plan `done`. The
   next checkpoint closes the row.

## Verify

From the main checkout:

```bash
dir=plans/261226-1335-land-refusal-names-step-live-proof/reports
[ "$(tail -1 "$dir/induced-timeout.txt")" = "RESULT: proven" ] &&
  grep -q '^machine: fg-server$' "$dir/records-fg-server.txt" &&
  grep -q ', 0 do not$' "$dir/records-fg-server.txt" && grep -q '^pending-chain records since: 0$' "$dir/records-fg-server.txt" &&
  grep -q ', 0 do not$' "$dir/records-fg-server2.txt" && grep -q '^pending-chain records since: 0$' "$dir/records-fg-server2.txt"
```

Pass: exit 0. A record of a release without the commit (step 5) makes it red; the closing report then names each such
record and its release, and that reading replaces the two counts of fg-server. No test is affected.

## Rollback

`git revert` of the land commit.
