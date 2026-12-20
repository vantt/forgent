# Phase 1: Config runs on Windows

Capability: `code:implement`. Wave 1.

## Inputs

- `plan.md` criterion 3; `reports/measurement.md` group "Config refuses" (34 Node cases, 37 Rust tests).
- `docs/platform/config/spec.md` (read first), `packages/config/rust/src/files.rs` (`read_beneath`), `provider.rs`
  (`unix_verbs`), `locks.rs`, `machine.rs`, `secrets_seam.rs`, `relocate.rs` (each `cfg(unix)` today), `grammar.rs`.
- The macOS phases of `plans/261220-1049-macos-ci-green/reports/` for how a platform driver was added behind its port.

## Files it may write

`packages/config/**`, `test/config/**`, and `plans/261220-1626-windows-ci-green/reports/**`.
The doctor registry row for `config-platform-unsupported` lives in `packages/distribution/contracts/doctor-registry.v1.json`
(phase 5 owns that crate): record the row to change in the report and let phase 5 or the lead apply it.

## Steps

1. Read the spec section on files and writes. State, in the report, what each `cfg(unix)` gate protects (no-follow open
   beneath a root, owner-only modes, advisory locks, atomic replace) and what the Windows primitive is for each
   (`CreateFileW` with `FILE_FLAG_OPEN_REPARSE_POINT` and a reparse-point check, ACL-private files, `LockFileEx`,
   `MoveFileExW` replace). A rule that cannot be enforced the same way is enforced by the nearest Windows equivalent
   or refused by name; it is never dropped.
2. Implement the Windows side of each gated function so `fgos config show|explain|check|set|unset|patch|migrate` behave
   as on Linux; remove the `config-platform-unsupported` and "patch window ... Unix only" refusals that no longer apply.
3. Run `cargo test -p fgos-config` on a Windows scratch run; fix every red test in the crate (path spelling, CRLF in
   fixtures, backslash JSON) in the crate, never by skipping a case.
4. Run the Node files under `test/config/**` and `test/helpers/config-fixture.test.mjs` (owned by phase 4, run here to prove) on a Windows scratch run with the
   release host built from the branch.
5. Linux and macOS: `cargo test -p fgos-config` stays green and no Unix path changes behaviour.

## Validation

Windows scratch run: `cargo test -p fgos-config` and the `test/config` and `config-fixture` Node files green. Linux:
`cargo test -p fgos-config` and the same Node files green.

## Risk and rollback

First Windows write path of Config: a mistake can lose a user's config. The Windows replace is atomic or refuses, and the
crate's existing failure-injection tests run on Windows too. One revert per commit; the `cfg(unix)` stubs stay readable
in history.
