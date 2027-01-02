# The claim-line rule on branch lands is proven

Result: proven. A branch land that writes a plan's claim line is refused and the trunk does not move.

- Commit tested: `28177ce33f7d7c2f36a53584bfa1be7928c8f5a6`, on `origin/main`, with no uncommitted source changes.
- Run by the supervisor, outside the fgOS gate, on 2026-12-26 with `proof/run-claim-line-proofs.sh`, all three in one run.
- Raw output: [claim-line-proofs.txt](claim-line-proofs.txt). It has no `skip:` line and ends with `RESULT: proven`.

## Results

```text
test plan_guard::a_branch_that_writes_a_plan_claim_line_refuses_and_other_plan_edits_pass ... ok
test wiring::head_relay::tests::the_plan_file_port_judges_the_plan_files_a_land_would_change_against_the_trunk_tip ... ok
test a_branch_land_that_writes_a_plan_claim_line_is_refused_before_the_trunk_moves ... ok
```

## Criteria

1. Met: the third test ran a real `fgos land` outside the gate and passed without skipping.
2. Met: the first two tests passed on the same tree, in the same run.
3. Met once this file is on `main` beside the raw output.

No code or test changed. No debt and no live-proof criterion remain. Row `p-3wx2u7adyr` closes through this plan.
