# Phase 8: Event-store Node files without file work

Capability: `code:implement`. Wave 1, no dependencies. Row: `p-mt5ckaxxjk` (code part; phase 10 removes the
exceptions).

## Inputs

- `plan.md` Outcome 8, criterion 9; the row (Done when).
- `src/event-store/config.mjs` (40 lines; reads the config section through the facade), `consumers.mjs` (53 lines;
  reads the consumer registry with `fs`), `seal-coalescing.mjs` (68 lines; hands pending seals to one detached child;
  used by `maintenance.mjs`, `src/runner/loop.mjs`, `src/state/consumer-event-gate.mjs`).
- Their held reasons in `components.yaml` (277-285) and `measure-layerings-after.md` line 145.
- The existing infra adapters `src/event-store/native.mjs` and `maintenance.mjs`.
- Tests: `test/event-store/consumers.test.mjs`, `test/event-store/seal-coalescing.test.mjs`.

## Files it may write

`src/event-store/config.mjs`, `src/event-store/consumers.mjs`, `src/event-store/seal-coalescing.mjs`,
`src/event-store/native.mjs`, `src/event-store/maintenance.mjs`, `test/event-store/consumers.test.mjs`,
`test/event-store/seal-coalescing.test.mjs`, and its report.

## Steps

1. Keep each file's rule (validation, registry shape, coalescing policy) and move its file reads, directory work and
   child spawn into the existing adapters (`native.mjs` for native and file work, `maintenance.mjs` for the detached
   child), passed in or imported from there. No new Node file.
2. Keep the callers' imports working (the three outside callers of `seal-coalescing.mjs`); the tests stay green
   unchanged in what they assert.

## Verify

`node --test test/event-store/`; `rg -n "node:fs|node:child_process" src/event-store/config.mjs
src/event-store/consumers.mjs src/event-store/seal-coalescing.mjs` is empty. Pass condition: criterion 9.

## Rollback

Revert the phase's merge commit.
