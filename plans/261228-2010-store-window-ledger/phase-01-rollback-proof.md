# Phase 1: prove what an older release does (gate)

## Context
The design's main unproven risk, plus correction 1 of `plan.md`. Uses only what exists on the base: no product code.
- `packages/store/rust/open/tests/previous_release.rs`: runs the real previous release, `#[ignore]`, needs
  `FGOS_PREVIOUS_RELEASE=<release dir>`.
- `packages/git/rust/src/wal.rs` (`Intent::validate`, `drains_by_housekeeping`), `publication.rs`, `ref_drain.rs`.
- `packages/store/rust/core/src/store.rs` (`merge_rules`, `prune`), `open/src/retention.rs`.

## Files owned
`packages/store/rust/open/tests/previous_release.rs` (extend; shared helpers may move into `open/tests/common/`).

## Steps
1. Get the previous release directory (tag from `node scripts/previous-release-tag.mjs`, or the installed release
   that precedes HEAD). Never point the test at a real store: scratch repo, own HOME and state home, local bare origin.
2. Make unfinished journal records on a test ref family for `refs/fgos/window/`, using the existing publication port,
   killed at each point: after intent, after the local ref move, during the push, during a leased delete, during a
   mirror fetch. Also one finished-but-uncompacted chain.
3. With the previous release run: a write, `events sync`, `events status`, `doctor`, a `land`, the drain
   (`fgos internal git drain-ref-chains`) and the way back where offered. Record which refuse, warn or ignore.
4. Then run the new code: every record finishes or is settled.
5. Retention: a ledger recorded `none, 1, mergeable` with a fold the old release does not have, events dated older
   than a day, no conversion age. Expect (from reading the code) the old release to prune and lose the state: assert
   what really happens. Repeat recorded `none, forever, mergeable`: expect every event kept.
6. Link: previous release as a peer of a clone holding events of a type it does not declare, then a floor of that
   ledger. Assert that other ledgers still exchange and nothing of the new one reaches its shared event ref.
7. Write the verdict in the test's module doc (behaviour words, no plan ids) and report it to the controller.

## Tests
`cargo test -p fgos-store-open --test previous_release -- --ignored`. Each step is an assertion, not a printout.

## Gate (decides before phase 2 starts)
- Old release unaffected by every record: continue as written.
- Blocked by a record: stop. Candidates to re-plan, none chosen: compact window chains before returning and settle
  them on the way back (`drain_ref_chains`); or push window refs through another journalled form.
- Step 5 does not show loss: keep the design's recorded form only if the test proves state survives.
- Link harms other ledgers: keep window ledgers out of exchange with peers lacking the type, and re-plan phase 3.

## Risk
No previous release available on the machine: report BLOCKED; do not replace it with a hand-made imitation.
Records may behave differently per release age: also run against the oldest database-era release if one is present.

## Rollback
Test-only change; revert the commit.
