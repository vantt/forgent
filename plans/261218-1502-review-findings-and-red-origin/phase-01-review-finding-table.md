# Phase 1: Review finding table

Capability: `code:implement`.

## Inputs

- `plan.md` here: Facts, D1 to D3, criteria 1 to 3.
- `packages/execution/rust/src/run_result/evidence.rs` (`review_gaps`, `real_value`, `PLACEHOLDERS`).
- `packages/execution/rust/tests/run_result.rs` test `a_review_claim_needs_a_diff_ref_and_a_verify_ref` (the owning
  proof; extend it, do not add a sibling file).
- `packages/workflow/rust/tests/admission.rs` test `a_review_or_validate_verdict_without_its_evidence_shape_is_no_receipt`
  and its helpers `write_review_case`, `verdict_settle` (the wiring proof).
- `packages/workflow/rust/src/admission/port.rs:201-397` (how a verdict receipt gets `passed`; read only).
- `domains/coding/task-specs/review-item.md`; `core/skills/_shared/coordination-driver.md:61` (disposition set).
- `packages/execution/engine/src/assignment/builder.rs:461` and the fixtures that record its prompt.

## Footprint

- packages/execution/rust/src/run_result/evidence.rs
- packages/execution/rust/tests/run_result.rs
- packages/workflow/rust/tests/admission.rs
- packages/execution/engine/src/assignment/builder.rs
- packages/execution/contracts/assignment/builder.json
- packages/execution/contracts/assignment/prompt.json
- domains/coding/task-specs/review-item.md

## Steps

1. Write the failing cases first, in the owning test `a_review_claim_needs_a_diff_ref_and_a_verify_ref` (rename it so
   the title names the finding table too). Cover these cases: a `pass` with `findings: []` is complete; a `pass` with
   only P2/P3 rows is complete; `findings` verdict (`assessment.verdict`) with no open P0/P1 row is a gap; `pass` with
   an open P0/P1 row is a gap; a row missing `id`, `evidence` (placeholder counts as missing), an unknown `severity`,
   `route` or `disposition` is a gap naming the row id; a P0 row with disposition `rejected` or `deferred` is not
   open. Record the red line.
2. In `review_gaps` (it now reads the claim's `assessment.verdict` and `findings`), add the table rules of D2, reusing
   `real_value` for the evidence text. Keep the vocabulary as `const` arrays beside the existing ones. A claim with
   no `findings` key is a gap ("names no finding table; an empty list on pass"), so a reviewer that ignores the new
   prompt is told what to add. Record the green line.
3. Extend the wiring test in `admission.rs`: a review settle whose claim has evidence refs, `pass` and only a P3 row
   yields a verdict receipt with `passed` true; a settle whose outcome is `blocked` yields no verdict receipt; the
   existing missing-ref case still yields `passed: false` and `receipt-evidence-missing`. Keep one test function.
4. Rewrite `review-item.md` Output: `assessment.verdict` `pass | findings`, `evidenceRefs` as today, `findings` as the
   table of D2 (field list, allowed values, "only an open P0 or P1 makes the verdict findings; P2/P3 ride a pass"),
   `status` as today. Drop `APPROVED | REJECT`.
5. Change the expected-output line in `builder.rs:461` to name `assessment.verdict: pass | findings` and the
   `findings` table. Regenerate the two fixtures with the crate's own fixture test (read how
   `packages/execution/engine/tests/assignment.rs` compares them; if they are compared verbatim, update the recorded
   strings to the new line and nothing else).
6. `rg -n "APPROVED \| REJECT" domains/coding packages/execution` prints nothing.

## Verify

```bash
cargo test -p fgos-execution --test all run_result::a_review_claim
cargo test -p fgos-workflow --test admission a_review_or_validate_verdict
cargo test -p fgos-workflow --test definition
cargo test -p fgos-execution-engine --test all assignment::
fgos coding test run --base <branch point>
```

Pass: every command exits 0, each named filter runs more than 0 tests, and the affected run shows no new red against
the branch point.

## Rollback

Revert the phase commit on the plan branch; nothing outside these files changes.
