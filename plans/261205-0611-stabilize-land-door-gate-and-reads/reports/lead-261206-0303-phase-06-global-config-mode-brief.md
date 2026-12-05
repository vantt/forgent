# Phase 6 fix unit: the test fixture writes the global config at mode 0600, as an install does (row p-5dp7ira76a)

## Proved cause

`test/rust-host/closing-block.test.mjs` "a clean doctor ends the tail..." fails because the first `fgos doctor --json`
after `init` is not clean: exactly one row names a fix, `config-global-permissions` FAIL
"config.yaml config-global-permissions (expected 600 found 664) -- fgos doctor --fix repairs it"
(unconfined diagnostic run by lead:SUPERVISOR 2026-12-06 03:02; output kept in
`plans/261205-0611-stabilize-land-door-gate-and-reads/reports/closing-block-diag2/doctor-0-doctor_--json.txt`).

The file is the run HOME's `~/.fgos/config.yaml` that `pinModelSource` in `test/rust-host/fgctl-init-fixture.mjs`
writes. Commit 8cbadfc21f moved that write from an explicit `{ mode: 0o600 }` write (dir `0o700`) to the shared
helper `writeGlobalConfig` in `test/helpers/config-fixture.mjs`, whose `writeConfigFile` writes with the default
umask (664). A real install keeps the global config at 0600 (the doctor row's rule), so the helper is what is wrong.

## Task

In `test/helpers/config-fixture.mjs`, make `writeGlobalConfig` write the global config file at mode 0600 (and create
its directory 0700 when it creates it), so every test that writes a global config gets what an install writes.
Use `fs.writeFileSync(..., { mode: 0o600 })` plus `fs.chmodSync(file, 0o600)` (a mode option does not change an
existing file). Keep project config writes as they are. No new helper, flag or file; do not touch
`fgctl-init-fixture.mjs` unless its comment now says something untrue.

## Files it may write

- `test/helpers/config-fixture.mjs`

## Acceptance

1. Run the tests of every file that calls `writeGlobalConfig` (`rg -l "writeGlobalConfig\(" test`) with
   `node --test <files>`; all pass, except files that need the machine install lock (`stage already in progress`,
   a confinement limit of this sandbox: name them, the lead runs them unconfined).
2. Summary names the files run and their results.

## Constraints

- Never weaken an assertion or add an env switch. Worker edits files and stops; the runner commits.

End with `Status: DONE | DONE_WITH_CONCERNS | BLOCKED | NEEDS_CONTEXT`, a one-line summary, and concerns.
