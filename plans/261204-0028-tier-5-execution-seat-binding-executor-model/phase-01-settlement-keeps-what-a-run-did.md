# Phase 1: Settlement keeps what a run did

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-2zlv4bmufu`, `p-x6xff73pgh`, `p-7hixnplas2`.

## Inputs

- `plan.md` Outcome 1, criterion 1; the three rows (Done when).
- `packages/execution/engine/src/settlement/pipeline.rs:901-907` builds `result.json` evidence without
  `preExistingDirt`, which is written only to `evidence.json` (`:745`); `commit_pins` (`unit_run/run.rs:85-87`) reads
  it from the result and so finds nothing. `packages/execution/rust/src/run_result/writer.rs:380` passes extra keys
  through. The takeover itself is in (`c7aa49a7eb`; tests from `tests/settlement.rs:1075`).
- `tests/unit_run.rs:1777` hand-injects the key, which hides the bug.
- Claim faults: `settlement/evidence.rs:430-450` sets `claim_invalid` for non-JSON, which refuses the round at
  `:205-211`; `run_result/reader.rs:3` says the reader never rewrites bytes; claim parsing in
  `packages/execution/rust/src/run_result/claim.rs`.

## Files it may write

`packages/execution/engine/src/settlement/pipeline.rs`, `packages/execution/engine/src/settlement/evidence.rs`,
`packages/execution/rust/src/run_result/claim.rs`, `packages/execution/engine/tests/settlement.rs`,
`packages/execution/engine/tests/unit_run.rs`, and its report.

## Steps

1. Carry `preExistingDirt` into the settled `result.json` evidence. Change `tests/unit_run.rs:1777` to stop
   injecting the key and show inherited `commit` edits committed end to end.
2. Add one repair rule to the claim parse: control characters inside JSON strings are escaped; the repair is
   recorded in the evidence (what was repaired, where); the stored bytes stay as written. Any other fault still
   refuses the round as today.
3. Tests: `preExistingDirt` reaches the result; a claim with a raw newline is repaired, logged and the round kept;
   a truly malformed claim still refuses.

## Verify

`cargo test -p fgos-execution-engine -p fgos-execution`. Pass condition: criterion 1.

## Rollback

Revert the phase's merge commit.
