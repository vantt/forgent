# Phase 2: provenance from retained chains only

## Inputs

- `plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-4-infra.md` F2.
- `docs/platform/git/spec.md`, §Retention, the Compaction bullet (line ~581): "ConfigChange chains stay retained
  because `hooks_provenance` reads them". And `Wal::next_config_sequence` (`packages/git/rust/src/wal.rs:3705`), which
  already reads ConfigChange chains through `retained()`.
- Code:
  - `packages/git/rust/src/driver.rs:2973-3030` (`fetch_mapping_provenance`: `wal.scan(WAL_SCAN_BOUND)` over operation
    directories and the whole ledger, then `compacted(id)` per entry, then skipping compacted entries);
  - `packages/git/rust/src/repository_config.rs:718-760` (`hooks_provenance`, the same pattern);
  - `packages/git/rust/src/wal.rs:3738` (`retained`: operation directories only, compacted ids skipped, fails closed);
  - callers, read only: `packages/event-store/rust/src/refspec.rs:16` (every sync), and
    `packages/event-store/rust/src/diagnostics.rs:27` (facts, doctor row, `events status`).
- Prior art: `git log -S'fetch_mapping_provenance'`. The function came in with `d1d4ec7eea` ("register repo-config ...
  install the events fetch mapping") and has scanned the whole ledger since then. Back then the ledger was small, so
  the scan cost nothing.

## Footprint

`packages/git/rust/src/driver.rs`, `packages/git/rust/src/repository_config.rs`,
`packages/git/rust/tests/publication.rs`, `packages/git/rust/tests/repository_config.rs`.

## Steps

1. **Confirm the invariant.** Check that no compaction path drains a ConfigChange chain:
   `rg -n "ConfigChange" packages/git/rust/src/wal.rs packages/git/rust/src/incidents.rs`, and read `compact_finished`
   and the per-kind compaction in Land/Sync. Record the finding in the commit message. If a path does drain one, stop
   and report to the lead: the plan's Risks section names the fallback, which keeps the scan for that kind only.
2. **`fetch_mapping_provenance` reads `wal.retained(WAL_SCAN_BOUND)`.** Drop the `scan` and the per-entry
   `compacted()` call. Keep the outcome filter, the remote match, the `config_sequence` sort and the
   `fetch-provenance-order-unknown` refusal unchanged. A corrupt retained chain still fails closed through
   `retained()` / `inspect`.
3. **`hooks_provenance` gets the same change.** If both now share the loop "retained ConfigChange chains with an
   approved outcome", extract one private helper in `driver.rs` and call it from both. That keeps one door and no copy.
4. **Tests**, extending the existing provenance tests in `packages/git/rust/tests/publication.rs` and
   `packages/git/rust/tests/repository_config.rs`: "fetch and hooks provenance give the same answer with 20 000
   remote-transfer ledger entries and one corrupt ledger entry present". The corrupt ledger entry proves no ledger
   entry is opened. Keep the existing test that a corrupt retained chain fails `git-wal-unreadable`, and add it if it
   is missing.

## Verify

```bash
cargo test -p fgos-git --test publication
cargo test -p fgos-git --test repository_config
cargo test -p fgos-event-store --test sync_review --test offline_sync
```

Pass: all green. The new tests run in well under a second with the 20 000-entry ledger.

## Rollback

`git revert` the phase commit. This is a read path only, with no state change.
