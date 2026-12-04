# Phase 7: host text and probe, report and remainder

Rows: `p-l23sjiury4`, `p-d3vxsgz6to`.

## Already done on main (p-d3vxsgz6to items 1 and 2)

- `--leg` is in the command manifest.
- The quoted Node stderr text is gone.

## What this phase fixed

- The `option` description of the question answer verb says it takes the letter as shown ("A to D"), the label
  also accepted. The option cap is four (`packages/questions/rust/src/usecase.rs:64`), so "A to D" is truthful; the
  manifest was regenerated with the repo command earlier and `node scripts/export-command-selectors.mjs --check`
  passes.
- A probe without `--record` leaves no directory in `<repo_root>/.fgos/assignments`. Ids are still claimed in the
  real store; each claimed `<id>` directory is removed when the rounds finish, and also when a later claim fails.
  The temp-folder approach is gone.
- Every non-`ok` harness row carries `reasonCode`: the run's failure code; else the classifier `matchedRule`; else the
  run's failure cause; else `no-failure-reported`. It no longer repeats the outcome. The panic fallback row carries
  `probe-panicked`.

## Proofs

- `a_harness_probe_that_does_not_record_leaves_no_assignment_and_its_failed_leg_carries_a_reason` runs
  `probe_one_account` (leg `harness`, no `--record`) against an empty temp project with no host available. The
  offline no-host path does reach the code: the row carries `reasonCode: "host-unavailable"`, and
  `.fgos/assignments` holds no directory afterwards.
- `a_leg_reason_is_the_failure_code_then_the_matched_rule_then_the_cause_never_the_outcome` owns the ordering.
- Run: `cargo test -p fgos dispatch_subs` (23 passed), `node --test test/cli/command-registry.test.mjs` (4 passed),
  `node scripts/export-command-selectors.mjs --check` (clean), `cargo fmt --check -p fgos` (clean).

## Remainder (outside this phase)

Direct-leg rows (`packages/execution/engine/src/accounts/account_probe.rs` 473-481) can carry a null reason. Phase 13
reopens the row with that.
