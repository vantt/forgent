# Phase 5: The questions crate reaches infra only through ports

Capability: `code:implement`. Wave 1, no dependencies. Scan defect D1.

## Inputs

- `plan.md` Outcome 5, criterion 5; `scan-tier-3.md` D1.
- `packages/questions/rust/Cargo.toml:8-15` depends on `fgos-host-runtime`, `fgos-git`, `fgos-identity`,
  `fgos-observe`, `fgos-process`. Uses: `caller.rs:5-6,95`, `usecase.rs:15-16`, `refcheck.rs:7`, `source.rs:7-10`.
- `questions` is `hexagon: domain` with no exceptions (`components.yaml` near 1149). The hexagon rule is report-only in
  `test/architecture.test.mjs` (about 3503-3507), so the finding shows only in the report.
- The host wiring `apps/fgos/src/wiring/questions.rs`, which builds the use cases.

## Files it may write

`packages/questions/**`, `apps/fgos/src/wiring/questions.rs`, and its report.

## Steps

1. Name each outside fact the crate needs (caller identity, ref check, source facts, process liveness) as a small
   port trait in the crate.
2. Implement the ports in `apps/fgos/src/wiring/questions.rs` with today's calls into identity, git, observe,
   host-runtime and process, and pass them into the use cases.
3. Drop the five dependencies from the questions crate's `Cargo.toml`; tests use in-crate fakes of the ports, and
   the host tests prove the wiring unchanged.

## Verify

`cargo test -p fgos-questions -p fgos`; `node --test test/architecture.test.mjs` (no hexagon finding for questions).
Pass condition: criterion 5.

## Rollback

Revert the phase's merge commit.
