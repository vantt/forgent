# Phase 8: integrate, closing gate, close

## Inputs

- `plans/261213-0816-stop-self-congestion/plan.md`: the acceptance criteria and the Unattended run section.
- The branches of phases 1 to 7 and 9. Phase 5 may be `withdrawn` if question 3 is answered "keep verifying every call".
- `core/instructions/ready-plan-runs-unattended.md`, "Done means others can rely on it".

## Footprint

`plans/261213-0816-stop-self-congestion/**`, `changelog.d/261213-0816-stop-self-congestion.md`.

## Steps

1. **Merge.** Make one integration worktree at the current trunk, and merge the phase branches in order 2, 3, 1, 4,
   6, 7, 5. Resolve conflicts with the sibling plans' landed changes in `scripts/test-affected.mjs` and
   `packages/run-supervisor/rust/src/head_request.rs` by keeping both intents (see the plan's Risks section).
2. **Changelog.** Write `changelog.d/261213-0816-stop-self-congestion.md` with `- Fixed:` and `- Changed:` bullets:
   - commands no longer start overlapping background syncs;
   - syncs no longer read the whole git ledger;
   - remote-transfer receipts are archived after 6 hours;
   - read-only backlog verbs skip the release check;
   - heavy test runs queue machine-wide;
   - the release gate seat waits in line by default;
   - if phase 5 landed, the release is verified at activation.
3. **Affected tests on the combined tree.** Run each phase's verify list again, together. A branch that passes alone
   does not prove the merge.
4. **Closing gate.** The lead runs `fgos release check --worktree <integrated worktree>`, and compares it with trunk at
   `base`, as the baseline. A red check that also fails at `base` is trunk red: join or ask for its owner row with
   `fgos supervisor raise --kind coordination-help --ref plan:261213-0816-stop-self-congestion --reason "trunk red: <check>"`.
5. **Land** with `fgos land <integrated branch>`.
6. **Closing report** `reports/closing-report.md`:
   - criteria 1 to 8, 10 and 11 with their evidence;
   - `## Named debt`: criterion 6 if phase 5 was withdrawn, naming its new backlog row;
   - one named follow-up for criterion 9 (`[live-proof: supervisor]`): after the next release activation, measure the
     burst, cold `backlog query ready`, cold `questions list`, and the `remote-*` count after 24 h, and record them in
     `reports/live-measure.md`;
   - the non-code follow-up from 2A (RAM to 64 GB or more, or a gate machine). Ask the secretary for one backlog row
     for each follow-up; this phase writes no backlog file.
7. **Status.** Set the plan `status: done` in the landing commit, once every merge-provable `[core]` criterion has
   evidence.

## Verify

```bash
node scripts/plan-contract-check.mjs --plan plans/261213-0816-stop-self-congestion
fgos release check --worktree <integrated worktree>
```

Pass: the plan check shows no error, and the release check shows no new red compared with `base`.

## Rollback

Revert the integration land commit, which is the single revert path. Then run
`fgos git compact --restore-archive` if receipts were archived under the new rule.
