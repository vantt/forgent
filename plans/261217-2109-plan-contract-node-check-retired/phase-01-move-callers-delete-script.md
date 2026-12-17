# Move the callers, delete the script, land

## Inputs

- The closing report of `plans/261217-2108-plan-contract-one-coding-verb` (parity result, timings).
- `git grep -n 'plan-contract-check' -- . ':!plans' ':!docs/history'`: the live list of callers.
- `plan.md`, Host steps: the first three are done before this phase starts.

## Files

Every path in the plan's `footprint`.

## Steps

1. Replace the script in `core/instructions/head-first-step-planner.md`, `core/instructions/ready-plan-runs-unattended.md`,
   `core/skills/_shared/plan-contract.md`, `domains/coding/AGENTS.md`, the planning skill and the golden
   `planner-task.txt`. In the contract, delete the paragraphs that tell other projects to check by reading: the verb
   ships with fgOS. In the doctrine, step 3 goes: step 4 (`fgos coding verify`) now runs it.
2. In `.githooks/pre-commit`, delete `planContractRefusal`, its stale comment and its call, with
   `test/githooks/plan-contract.test.mjs` and the mention in `test/e2e/root-file-guard-hook.test.mjs`.
3. Delete `scripts/plan-contract-check.mjs` and `test/scripts/plan-contract-check.test.mjs`, and their rows in
   `test/node-files-baseline.txt` and `test/suite-baseline.json`. Keep `test/scripts/fixtures/fast-lane-plan/`: the
   supervision crate and the pack read it.
4. In `components.yaml`, drop the script's path and exception from `supervision`. Update the comments in
   `questions.rs` and `portfolio_verdict.rs`.
5. In the four specs, change what describes today; leave dated history lines as they are and add one entry to the
   supervision history.
6. Write the changelog fragment, run `verify.regenerate.run`, commit what it changed.
7. Prove criterion 3 with a scratch branch that breaks a plan and is never landed. Then verify, closing gate, land, and
   write `reports/closing-report.md` with the table of retired tests and their owners.

## Verify

Criteria 1 to 5 of `plan.md`.

## Rollback

`git revert -m 1 <land commit>`, landed as its own branch. The owner removes the config entry.
