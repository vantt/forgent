# Phase 3: short retention for remote-transfer receipts

## Inputs

- `plans/reports/audit-261213-0036-coding-domain-speed-audit/audit-4-infra.md` F2: 124 149 of 126 522 ledger entries
  are `remote-*` receipts, and 4 158 to 5 672 more arrive each day.
- Owner decision 5A (2026-12-13, question 1 records it): `remote-*` receipts are archived after hours, not deleted.
  The operation was run once today (`fgos git compact`, 5 445 entries archived).
- `docs/platform/git/spec.md` §Retention (line ~575 "for 30 days", line ~581 the Compaction bullet), and the decision
  entries of 2026-12-11 (the sweep compacts a crowded journal) and 2026-11-26 (scan bound).
- Code:
  - `packages/git/rust/src/incidents.rs:667` (`LEDGER_ARCHIVE_AFTER_DAYS = 30`), `:681-745`
    (`compact_git_journal`: the message text), `:758` (`compact_git_journal_when_crowded`: the sweep's door; unchanged);
  - `packages/git/rust/src/wal.rs:3467` (`archive_old_ledger(now, max_age, bound)`), `:3520`
    (`restore_ledger_archive`);
  - `packages/git/rust/src/publication.rs:1445` (`transfer_id`: `remote-<pid>-<nanos>-<n>`, never reused; read only).
- Prior art: `02c9281695` ("fgos git compact drains finished chains and archives the old ledger"), which introduced the
  30-day constant as the owner's decision.

## Footprint

`packages/git/rust/src/wal.rs`, `packages/git/rust/src/incidents.rs`, `packages/git/rust/tests/incidents.rs`,
`docs/platform/git/spec.md`.

## Steps

1. **One rule in one place.** In `incidents.rs`, beside the 30-day constant, add
   `REMOTE_RECEIPT_ARCHIVE_AFTER_HOURS = 6`. Add one function `ledger_archive_age(id) -> Duration` that answers 6 h for
   an id starting with the transfer prefix and 30 days otherwise. Take the prefix from `publication.rs`'s
   `transfer_id` through a shared `pub(crate) const`; do not copy the string.
2. **`archive_old_ledger` takes the rule, not one age.** Change its `max_age: Duration` argument to
   `max_age: &dyn Fn(&str) -> Duration`, and move its one caller (`compact_git_journal`) in the same change (L10). The
   existing guards stay as they are: entries are moved, never deleted, an entry whose operation directory is present
   stays, and the bound is kept.
3. **Message.** `compact_git_journal`'s message says "archived N ledger entries (remote-transfer receipts after 6
   hours, others after 30 days)".
4. **No new trigger.** The supervision sweep's pass (`compact_git_journal_when_crowded`, past 256 retained chains, at
   most 5 000 moves every 5 minutes) already runs `compact_git_journal`, so it applies the new rule. Remote chains are
   retained until compacted, and that compaction happens in the same pass, so the ledger never gathers receipts the
   pass does not see.
5. **Tests**, extending `packages/git/rust/tests/incidents.rs`: "compaction archives remote-transfer receipts older
   than 6 hours and keeps other ledger entries for 30 days; restore returns both". Set entry mtimes with `filetime`, or
   with the helper the existing archive tests use. The existing sweep proof
   `the_sweeps_pass_compacts_finished_chains_only_when_crowded_within_its_bound_and_keeps_unfinished_ones` must stay
   green unchanged.
6. **Spec (`docs/platform/git/spec.md`).**
   - In §Retention, change the two "30 days" sentences to the two-row rule.
   - Add one decision-history entry dated 2026-12-13 with: cause (the ledger grows by 5 000 a day and is scanned on
     every sync); decision (owner 5A); reverse (`fgos git compact --restore-archive`); and phase 2's fact, that
     fetch-mapping and hooks provenance read the retained ConfigChange chains only, never the ledger.

## Verify

```bash
cargo test -p fgos-git --test incidents
cargo test -p fgos-git --lib wal::
```

Pass: green. The new test shows a 7 h old `remote-*` entry in `compacted-archive/entries`, a 10-day-old non-remote
entry still in `compacted`, and both back after restore.

## Rollback

`git revert` the phase commit. Entries already archived under the new rule return with
`fgos git compact --restore-archive`. The archive format is unchanged.
