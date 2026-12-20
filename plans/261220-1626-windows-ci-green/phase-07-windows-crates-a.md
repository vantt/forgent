# Phase 7: Bring the host and the execution crates back to Windows

Capability: `code:implement`. Wave 2.

## Inputs

- `plan.md` criterion 1; `reports/measurement.md` (Rust table); the phase 1, 2 and 3 reports (which reds they cleared).
- Crates: `fgos` (apps/fgos), `fgos-execution-engine` (67 red), `fgos-run-supervisor`, `fgos-session-host`,
  `fgos-terminal-control` (17), `fgos-host-runtime`, `fgos-execution`, `fgos-human-gate`.

## Files it may write

`apps/fgos/**`, `packages/execution/engine/**`, `packages/run-supervisor/**`, `packages/session-host/**`,
`packages/terminal-control/**`, `packages/host-runtime/**`, `packages/execution/rust/**`, `packages/human-gate/**`, and
`plans/261220-1626-windows-ci-green/reports/**`.

## Steps

1. Start from main with phases 1 to 3 landed. Re-run the per-crate Windows scratch measure for these crates and drop every
   red the drivers cleared.
2. Group what is left by cause and fix each once in its owning crate: verbatim `\\?\C:\...` path spelling in refusal texts
   and comparisons, `InvalidFilename` (os error 123) from a name with `:` or a trailing dot, JSON fixtures with backslash
   paths, `herdr` driver capabilities `tab.create` and `read.screen` that Windows reports `Unsupported`, "workspace root
   resolves through a link" checks that a Windows temp directory trips, tests that start `/bin/true` or `flock`.
3. A herdr terminal driver that truly cannot work on Windows is a named capability gap in the driver and a backlog row, and
   the test asserts the refusal by name; it is not skipped.
4. Run `cargo test -p <crate> --no-fail-fast` per crate until each is 0 red on Windows; Linux stays green.

## Validation

Windows scratch run: each crate above green. Linux `cargo (workspace)`: green.

## Risk and rollback

Many small fixes in production code; each cause is its own commit so one reverts alone.
