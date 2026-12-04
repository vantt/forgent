# Phase 1: The process judge never equates two unknown namespaces

Capability: `code:implement`. Wave 1. Row: `p-3ufw4txiaf` (T0, process).

## Inputs

- `plan.md` Outcome 1, criterion 1.
- `packages/process/rust/src/facts.rs` near 218-230 (`judge` compares `pid_ns` strings); the Linux reader writes
  `"unknown"` when the read fails (`linux.rs` near 110); `packages/process/rust/src/control.rs` near 302
  (`out_of_scope`, `tuple_of`, the same comparison).
- `packages/process/contracts/process-facts.judge.v1.json` and `packages/process/rust/tests/judge_vectors.rs`.

## Files it may write

`packages/process/rust/src/facts.rs`, `packages/process/rust/src/control.rs`,
`packages/process/rust/tests/judge_vectors.rs`, `packages/process/contracts/process-facts.judge.v1.json`, its report.

## Steps

1. Treat an unreadable namespace as unknown in both comparisons (never equal to another unknown): the verdict is
   `Unknown` unless the anchor rule proves `Dead`.
2. Add the vector (two unreadable namespaces judged unknown) to the contract and the test; keep every existing vector
   passing.

## Verify

`cargo test -p fgos-process`. Pass condition: criterion 1.

## Rollback

Revert the phase's merge commit.
