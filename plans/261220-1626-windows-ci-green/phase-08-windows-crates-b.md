# Phase 8: Bring the store, observe and coding crates back to Windows

Capability: `code:implement`. Wave 2.

## Inputs

- `plan.md` criterion 1; `reports/measurement.md` (Rust table); the phase 1, 2 and 3 reports.
- Crates: `fgos-coding` (domains/coding/rust, 20 red), `fgos-observe` (13), `fgos-mailbox` (7, hook-fact contract
  parse), `fgos-identity` (6, mint and project), `fgos-questions` (38, mostly the Event Store refusal),
  `fgos-process` (2, containment), `fgos-durable-file`, `fgos-yaml-doc`, `herdr-fgos-common`, `fgos-work-state`,
  `fgos-supervision`, `fgos-agent-context-engine`, `fgos-agent-start-context`.

## Files it may write

`domains/coding/rust/**`, `packages/observe/**`, `packages/mailbox/**`, `packages/identity/**`, `packages/questions/**`,
`packages/process/**`, `packages/durable-file/**`, `packages/yaml-doc/**`, `packages/herdr-fgos-common/**`,
`packages/work-state/**`, `packages/supervision/**`, `packages/agent-context-engine/**`, `packages/agent-start-context/**`,
and `plans/261220-1626-windows-ci-green/reports/**`.

## Steps

1. Start from main with phases 1, 2 and 3 landed. Re-run the per-crate Windows scratch measure for these crates and drop
   every red the drivers cleared (the Event Store and Config consumers should be green).
2. Group what is left by cause and fix each once in the owning crate: the mailbox adapters contract names a hook-fact
   topology that the Windows reader rejects; `fgos-identity` mint and project tests need a real `git` found the Windows
   way; `fgos-process` Windows containment (`containment_windows.rs`); `fgos-durable-file` rename-over-existing;
   `fgos-yaml-doc` and `herdr-fgos-common` path and line-ending assumptions; `fgos-observe` transcript scanning.
3. Never skip a test; a Windows-only gap is a named gap with a backlog row.
4. Run `cargo test -p <crate> --no-fail-fast` per crate until each is 0 red on Windows; Linux and macOS stay green.

## Validation

Windows scratch run: each crate above green. Linux `cargo (workspace)` and the macOS leg: green.

## Risk and rollback

As phase 7: one commit per cause.
