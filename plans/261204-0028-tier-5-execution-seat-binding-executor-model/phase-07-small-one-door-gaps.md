# Phase 7: The small one-door gaps close

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-mvmu43qscr`, `p-ol7sca34qj`, `p-3kvwrih3jc`,
`p-mxscp3uijh`.

## Inputs

- `plan.md` Outcome 7, criterion 7; the four rows (Done when).
- `packages/execution/rust/src/run_result/reader.rs:766-774` reads a run record with no limit; the unit-summary
  reader caps at 1 MiB (`packages/run-result/rust/src/unit_summary.rs:11`). The doctor's host timeout is 5 s.
- `src/runner/dispatch/provider-credential-probe.mjs:33-37` walks PATH by hand; the door is `findExecutableOnPath`
  (`src/runner/paths.mjs:168`). Test `test/runner/provider-credential-probe.test.mjs`.
- `src/session-host/head-request.mjs:156` (`entryWithin`): a literal write entry must match both `p` and `p/x`, so
  `x.md` fails against `*.md`; called from `:486`. Test `test/session-host/head-request.test.mjs`.
- `packages/seat-binding/rust/Cargo.toml:8` declares `fgos-host-runtime`, unused in `src/`.
  `packages/execution/rust/Cargo.toml:12` now depends on host-runtime directly, so the row's "no tokio" criterion is
  out of its reach (re-scoped in the closing report).

## Files it may write

`packages/execution/rust/src/run_result/reader.rs`, `src/runner/dispatch/provider-credential-probe.mjs`,
`test/runner/provider-credential-probe.test.mjs`, `src/session-host/head-request.mjs`,
`test/session-host/head-request.test.mjs`, `packages/seat-binding/rust/Cargo.toml`, `Cargo.lock`, and its report.

## Steps

1. Cap the run-record read the way the unit-summary reader does; over the cap is a named refusal (in-file test).
2. The credential probe uses `findExecutableOnPath`.
3. A literal write entry is covered when the footprint matches it as a path; directory coverage (`p/x`) applies
   only to an entry that names a directory (trailing `/` or an existing directory). One test: a glob-covered
   literal accepted, a path outside refused.
4. Drop the unused dependency.

## Verify

`node --test test/runner/provider-credential-probe.test.mjs test/session-host/`; `cargo test -p fgos-seat-binding -p
fgos-execution`. Pass condition: criterion 7.

## Rollback

Revert the phase's merge commit.
