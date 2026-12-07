# Phase 2: Git floor verdict not stored after an I/O error

Row: p-nncz5kvdtl. Discussion §3 rows 2, 15. Capability: `code:implement`.

## Inputs
- `packages/git/rust/src/driver.rs` :424 (`require_floor`), :1641-1671 (`probe_floor`/`record_floor`), :1763-1783
  (only EACCES/EROFS mark a probe non-persistent), :1820-1833; inline tests near :3316 and :3967.
- `docs/platform/git/spec.md` (floor rule, read only).

## Footprint
`packages/git/rust/src/driver.rs`, `changelog.d/261207-1719-umbrella-git-floor.md`.

## Steps
1. Make any I/O failure of the probe (ENOSPC, EIO, a failed write of the scratch file, not only EACCES/EROFS) yield a
   non-persistent verdict, and never record an `unsupported` verdict caused by an I/O error.
2. Extend the existing inline floor tests: a probe whose scratch write fails with ENOSPC leaves no stored verdict and
   the next `require_floor` probes again; a successful probe still persists.
3. Changelog fragment (`- Fixed:`).

## Verify
`cargo test -p fgos-git floor` green. Pass: the new case and the existing persistence cases pass.

## Rollback
`git revert` the phase commit.
