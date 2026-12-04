# Phase 5: CI builds the host before the head-request test

Capability: `code:implement`. Wave 1. Row: `p-a5t3cpjiec` (T4, run-supervisor).

## Inputs

- `packages/run-supervisor/rust/tests/head_request.rs` near 2846 (asserts "build the host first: cargo build -p fgos
  --bin fgos"); `.github/workflows/process-containment.yml` near 64-66 (runs `cargo test` with no host build).

## Files it may write

`.github/workflows/process-containment.yml`, its report.

## Steps

1. Build `cargo build --locked -p fgos --bin fgos` before the job's `cargo test`.
2. Record in the report the first CI run of the job after merge, or name the wait (criterion 6's debt-ok part).

## Verify

The workflow file parses (`node -e` YAML read through the YAML door, or `actionlint` if present); locally `cargo build
-p fgos --bin fgos && cargo test -p fgos-run-supervisor --test head_request` passes. Pass condition: criterion 6.

## Rollback

Revert the phase's merge commit.
