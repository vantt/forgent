# Phase 2: A provider stop commits nothing and moves the walk on

Capability: `code:implement`. Acceptance criterion 2 of `plan.md`.

## Inputs

- `plan.md` of this plan (Outcome item 2, Risks).
- `packages/execution/engine/src/steps/settle_attempt.rs` `provider_stop_of` (`usage-limit` maps to cause
  `quota`; returns `None` when the worker claimed).
- `packages/execution/engine/src/settlement/evidence.rs` (exit 0, not read-only, changed files and no claim give
  `("completed","inferred","pass")`; no claim and no report give `failure("unknown","no-report")`).
- `packages/execution/engine/src/settlement/pipeline.rs` (the `failureOverride` for `provider-limit`; the
  `assessmentOverride` taken from the evidence facts; `classify_fault` is called from here).
- `packages/execution/engine/src/unit_run/run.rs`, read only: the commit gate
  (`if !role.read_only && result["outcome"] == "pass"`), `after_attempt` (walk ends unless `provider-limit`).
- `packages/execution/engine/src/accounts/fault.rs` `classify_fault`, read only (cause `quota` quarantines,
  temporary).
- `packages/execution/engine/tests/unit_run.rs` `a_round_commits_only_the_declared_writes_and_leaves_the_rest`
  (the owning proof of the commit; extend this file).
- Backlog row p-kxvb3kyj6s.

## Files it may write

- `packages/execution/engine/src/steps/settle_attempt.rs`
- `packages/execution/engine/src/settlement/evidence.rs`
- `packages/execution/engine/src/settlement/pipeline.rs`
- `packages/execution/engine/tests/settlement.rs`
- `packages/execution/engine/tests/unit_run.rs`

## Steps

1. Write the failing test first in `tests/unit_run.rs`: a write unit whose first attempt exits 0 with receipt
   reason `direct:blocked:usage-limit`, no claim and a changed file inside `writes`. Expect: the attempt settles
   `provider-limit` with cause `quota`, no commit is made (the branch head is unchanged), the account is
   quarantined in the account state, and the next attempt (`1-fb1`) binds a different candidate. Add the claimed
   case: the same receipt with a `done` claim keeps today's answer (pass, commit).
2. Find where the inferred pass survives the provider-limit override (the evidence facts' verdict reaches
   `assessmentOverride` while `failureOverride` carries the provider failure) and make a provider stop win over
   an inferred pass: when `adapter_outcome` is `provider-limit` and the worker did not claim, the facts carry no
   `pass` verdict. Change only that rule; do not touch the commit gate in `run.rs`.
3. Add the settlement-level case to `tests/settlement.rs`: the same inputs give outcome `provider-limit`,
   failure cause `quota`, never `pass`.

## Verify

`cargo test -p fgos-execution-engine --test unit_run` and `cargo test -p fgos-execution-engine --test settlement`
pass, including the existing commit tests.

## Rollback

`git revert <sha>` of this phase's squash commit.
