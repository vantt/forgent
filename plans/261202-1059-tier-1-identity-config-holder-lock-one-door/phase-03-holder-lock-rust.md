# Phase 3: Holder-lock Rust: stdio files, bounded scan, Windows status, one home rule

Capability: `code:implement`. Wave 1, no dependencies. Rows: `p-hcwmgb6gkg`, `p-2uvsezinns`, `p-vp347fcigr`,
`p-n22bigucgp`.

## Inputs

- `plan.md` Outcome 3, criteria 3 and 4, and the Risks entry "One home rule changes Windows".
- The four rows under `plans/backlog/`.
- `packages/holder-lock/rust/src/port.rs` (the Unix refusal of `BorrowStdio::Files`, about 1230) and
  `packages/process/rust/src/mapped.rs` (`MappedStdio::File`, read only).
- `src/route.rs` `within()` (614) and its callers in the scan loops (about 672, 723).
- `src/status.rs` (the five Unix-assuming tests, about 1442-1458); `.github/workflows/holder-lock-cross-platform.yml:58`
  and `release-assets-check.yml` (about 216).
- `src/state_root.rs` (`FGOS_STATE_HOME`, `XDG_STATE_HOME`, `HOME`) and `packages/config/rust/src/machine.rs`
  (`HOME_VAR` 95-112); door `packages/component-authority/model/doors/global-fgos-directory.yaml` (read only; phase
  8 drops the debt line).
- Owning tests: `tests/borrow_io.rs`, `tests/state_root_vectors.rs`.

## Files it may write

`packages/holder-lock/rust/src/port.rs`, `route.rs`, `status.rs`, `state_root.rs`,
`packages/holder-lock/rust/tests/borrow_io.rs`, `packages/holder-lock/rust/tests/state_root_vectors.rs`,
`packages/config/rust/src/machine.rs`, `.github/workflows/holder-lock-cross-platform.yml`,
`.github/workflows/release-assets-check.yml`, `changelog.d/261202-1059-one-home-rule.md`, and its report.

## Steps

1. Accept `BorrowStdio::Files` on Unix by mapping it to `MappedStdio::File`; one proof in `borrow_io.rs`.
2. Canonicalize each process cwd once per scan, before the loops, with a bounded wait so an unresolvable cwd counts
   as unreadable instead of holding the scan; a unit test proves one canonicalization per cwd.
3. Make the five lock-status tests platform-neutral (no EISDIR or Unix-path assumptions), and make the Windows job
   run `cargo test -p fgos-holder-lock --lib`.
4. One home rule in `state_root.rs` (`pub fn home_dir() -> Option<PathBuf>` from `OsString`, blank counts as unset,
   `HOME` then `USERPROFILE` on Windows). The state root, config's global directory (`machine.rs`) and the purge
   guard use it; delete config's own lookup. Vectors in `state_root_vectors.rs`. Write the changelog fragment for
   the Windows change.

## Verify

`cargo test -p fgos-holder-lock -p fgos-config`; `cargo check -p fgos-holder-lock -p fgos-config --all-targets
--target x86_64-pc-windows-msvc`. Pass condition: criterion 3. Criterion 4 is proven on CI in phase 9.

## Rollback

Revert the phase's merge commit.
