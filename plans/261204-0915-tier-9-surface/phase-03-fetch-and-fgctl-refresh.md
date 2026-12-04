# Phase 3: Fetch needs a version when a base is set; upgrade refreshes the machine fgctl

Parked: reviewed and ready on branch tier-9-surface/p03b; its land is refused land-abandoned-writer-mismatch until the old Land chains of writer 711df800 are settled; lifts: q-darpvjfviw

Owner answer q-hpop5mji6y (A): the gc-test clause of step 3 is out; steps 1, 2 and the malformed-scan refusal close the phase; p-k4tf5aerpc stays open.

Capability: `code:implement`. Wave 1. Rows: `p-g3erqtmmib`, `p-i3ljk3empb`, `p-k4tf5aerpc` (added 2026-12-04; its row says holder-lock, but the refusal comes from `git_gate.rs`).

## Inputs

- `plan.md` Outcome 3, criterion 3; the rows' Done-when (which tests to add and which to retire).
- `packages/distribution/rust/src/fetch.rs` near 437-445 (`resolve_latest_tag` asks `<base>/releases/latest`);
  `install.sh` (`FGCTL_VERSION`, near 29); `scripts/install.ps1` near 94.
- `apps/fgctl/src/main.rs` near 50 (`current_exe`); `packages/distribution/rust/src/fgctl_refresh.rs` near 133-147.
- `packages/distribution/rust/src/git_gate.rs` near 209-237 (any unreadable process on the machine makes the gate
  refuse); the gc upgrade test near `test/rust-host/fgctl-upgrade.test.mjs:716`.
- Tests: `packages/distribution/rust/tests/fetch_download.rs`, `test/install/install-sh.test.mjs`,
  `test/install/install-ps1.test.mjs`, `test/rust-host/fgctl-upgrade.test.mjs`.

## Files it may write

The files above, and its report.

## Steps

1. In each of the three doors, a set base with no version refuses naming `FGCTL_VERSION`; the default GitHub base keeps
   its "latest" behaviour only where the row allows it. One test per door; retire the mirror "latest follows the
   redirect" tests the row names.
2. `refresh_fgctl` judges and refreshes the installed fgctl path (the machine shim location), not `current_exe`. Test:
   upgrade run from another fgctl binary leaves the machine fgctl matching the release.
3. The gate judges only processes that could hold the project (its own process port, faked by a fixture process table
   in the test); an unreadable unrelated process no longer refuses it. The gc upgrade test passes with one present,
   and still refuses for the project's own live process. No new Node file.
4. The ps1 test runs where `pwsh` exists; record in the report whether it ran.

## Verify

`cargo test -p fgos-distribution --test fetch_download`, `node --test test/install/install-sh.test.mjs
test/install/install-ps1.test.mjs test/rust-host/fgctl-upgrade.test.mjs`. Pass condition: criterion 3.

## Rollback

Revert the phase's merge commit.
