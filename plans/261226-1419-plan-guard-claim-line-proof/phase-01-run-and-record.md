# Phase 1: Run the proofs and record them

Capability: code:test. Implements D1 to D3 of
`plans/discussions/ds-3lyloqtojo-discover-p-3wx2u7adyr/DISCUSSION.md`.

## Inputs

- `plan.md` of this directory: Acceptance criteria and Facts.
- The three tests named there.

## Files

- `plans/261226-1419-plan-guard-claim-line-proof/reports/claim-line-proof.md` (new), written on the plan branch

## Steps

1. Ask the supervisor once to run the first proof, in its own shell and never through `fgos run` (a worker is under the
   gate, where the test skips):

   ```bash
   fgos supervisor raise --kind coordination-chore --ref plan:261226-1419-plan-guard-claim-line-proof \
     --reason "run the command block of step 2 in plans/261226-1419-plan-guard-claim-line-proof/phase-01-run-and-record.md yourself, from the main checkout; one build and one test"
   ```

2. The supervisor's command, from the main checkout:

   ```bash
   out="$PWD/.fgos/runtime/tmp/claim-line-cli-proof.txt"
   export ORT_LIB_LOCATION="$(node -e 'import("./scripts/ort-static.mjs").then((m) => console.log(m.archiveDirectory()))')"
   { echo "commit: $(git rev-parse HEAD)"
     echo "changed source files: $(git diff --name-only HEAD -- apps packages domains core Cargo.toml Cargo.lock | wc -l)"
     cargo test -p fgos --test supervision_verbs a_branch_land_that_writes_a_plan_claim_line -- --nocapture
   } > "$out" 2>&1; grep -E '^commit|^changed|skip:|^test result' "$out"
   ```

   When its sandbox refuses the build or the output has a `skip:` line, it passes the same block to the unconfined
   `lead:SUPERVISOR` session, as its guide says for work its confinement refuses.
3. In the plan worktree, on the commit of step 2 (merge `origin/main` first if the branch lacks it), run the other two:

   ```bash
   export ORT_LIB_LOCATION="$(node -e 'import("./scripts/ort-static.mjs").then((m) => console.log(m.archiveDirectory()))')"
   cargo test -p fgos-supervision --test all a_branch_that_writes_a_plan_claim_line
   cargo test -p fgos --bin fgos the_plan_file_port_judges_the_plan_files
   ```

4. Read the output file of step 2 whole. It counts only with `1 passed`, no `skip:` line and `0` changed files. Every
   proof must have run: `0 passed` is not a pass. When a test was renamed, name the one that now proves the behaviour.
5. Write the report, at most 30 lines: the commit, each command, its result line, and one line per criterion.
6. If a proof is red, change no code: record it in the report, leave the row open, and raise `coordination-help`.
7. Otherwise commit, run the pre-land verify and `fgos land` of the plan branch, then set the phase and the plan `done`.
   The next checkpoint closes the row.

## Verify

```bash
out=.fgos/runtime/tmp/claim-line-cli-proof.txt   # in the main checkout
grep -q '^test result: ok. 1 passed' "$out" && ! grep -q 'skip:' "$out" &&
  grep -q '^changed source files: 0$' "$out"
```

Pass: exit 0, and both commands of step 3 end with `1 passed; 0 failed`. No other test is affected: the change is one
report.

## Rollback

`git revert` of the land commit.
