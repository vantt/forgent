# Closing evidence

## Delivered
Landed on main as `16c8697cf9` (2026-12-29 01:20 +07). Backlog row: p-jgskfk2czl. No ledger declares `git-window`;
declaring one belongs to plan 261226-1826-allocator-ledger-and-board.

## The land's verify
`fgos coding verify` of the landed head `344954dac2` against `4dc89b34c0`: passed, 2026-12-28T18:20:05Z, tree
`9f0b738ab1`.

## Against the real previous release (A6, A7)
Run 2026-12-29 on fg-server2. The release before the land is `sha256:84b4f53cc7ef…` (source `5751d38400`, the base of
this plan). The release from before the database, `sha256:9ec796834580…`, serves the two tests that need one.

    FGOS_PREVIOUS_RELEASE=<84b4f53c…> FGOS_PRE_DATABASE_RELEASE=<9ec79683…> \
      cargo test -p fgos-store-open --test previous_release -- --ignored

Result: 7 passed, 0 failed (931 s). Among them:

- `what_the_previous_release_takes_of_a_window_ledger_over_the_link_stays_off_its_event_ref` (A6)
- `a_window_ledger_loses_nothing_over_a_rollback_after_a_killed_push_and_stays_off_the_event_refs` (A6, A7)
- `the_previous_release_works_beside_every_unfinished_window_record` (A7)
- `the_previous_release_loses_a_ledger_recorded_for_days_and_keeps_one_recorded_for_ever` (A7)

The test sources are those of branch `plan/store-leftover-chores`, which changes only how the two pre-database tests
name their release.

## Not proven here
The other acceptance criteria rest on the land's verify and the tests named in the phase files; they were not run
again for this close.
