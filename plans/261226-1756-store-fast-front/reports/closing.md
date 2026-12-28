# Closing report of the Store plan (phases 1-21 and 24, then integration)

Written 2026-12-27 on branch `store-fast-front/p6`; brought up to date with main (`0de5d6c7f3`) on 2026-12-28.

Evidence: `acceptance.md`, `red-team-coverage.md`, `rows-evidence.md`, `open-items.md` (outcomes), `backlog-sweep.md`.

## What shipped

- Landed on main and released. Fixes landed after the first release: slow sync over long history, two clones waiting
  for each other, a conversion beside a writer that never pauses, receive cost, unpublished causes of pushed events
  (`integrate/261228-store-and-watcher`, `5751d38400`; `51f69c74c5`).
- On `fg-server2` the store answers in database form; `events status` there sees the other machine's clone on this
  release.
- Criterion 8, early reading only, not the live proof: on `fg-server2` at 2026-12-28 14:52 UTC `linkDelay` was
  `count` 100, `p95Ms` 2275 (bound 5 s). The other machine was not read.

## Checks

The table is the run of 2026-12-27, before those fixes. This report records no later full run.

| Check | Result |
|---|---|
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | passes (final code) |
| `cargo fmt --all --check` | passes |
| `fgos coding authority check --all` | ok; 1 known violation (`supervision/watcher.rs -> steps.rs`), 0 new |
| `fgos coding authority render --check` | no drift |
| `cargo test --locked --workspace --no-fail-fast` | 7270 passed, 3 failed, 24 ignored, see below |
| `node scripts/run-tests.mjs --test-concurrency=8` | 1461 passed, 11 failed, 3 skipped, see below |

The three workspace failures: a `mailbox_body` test needed the machine id of the machine running it (fixed, passes);
the mail hand-off bound of `message_bus` (p99 2.7 s for 2 s) and the one second of `eight_writers` missed while the host
was at load 30 to 50 (both pass alone at load 15: `message_bus` 5 of 5, `eight_writers` three release runs).

The eleven node failures: nine came from running the suite with no terminal (`asker-unresolved`); one was a test crate
linking `rusqlite` against the store boundary and one the old store name in a new test (both fixed). The six files they
are in were run again on the final code under a terminal: 101 of 101 pass. The whole node suite was not run a second
time, and the whole workspace suite was not run again after the last three commits (`knowledge.rs`, one unit test, the
test-only export of the SQL adapter); their own tests, clippy and fmt were.

## Release rehearsal (`../release-rehearsal.md`)

Known from the upgrade runbook kept outside the repository on `fg-server2`
(`/home/vantt/fgos-backup-261228/real-upgrade-runbook.md`), which marks what was rehearsed on scratch copies: upgrades
of scratch copies of both machines' stores, the way back, and one machine on the old release syncing with one on the
new. Not found in any record: step 1, step 2 (`fgos release check`) and step 5's watched day as the checklist words
them. So the checklist is **not recorded as passed**. The releases were activated all the same.

## Store documentation admission

No record of a `fgos doc` admission of the store documentation was found. It is not claimed as done.

## Rows the plan cites and keeps open

| Row | Why it stays open |
|---|---|
| p-7a5iu2ferg | holds over 10 s have no named cause; the 24 h measure of lock holds is not taken |
| p-mg74o2g2lf | the keeper and documentation-scan tests are outside the Store |
| p-lkankv25yz | part of its named tests was not run |
| p-hmx2bqbepf | nothing was done for it |
| p-kwhf2xc2mi | no test that a release gate leaves `refs/fgos` as it found them |
| p-r2x5lpgkpv | the cause of the ref deletion was never found |
| p-hjuv72ytaa | the writer is inferred, not shown; the 20 runs under load were not done |
| p-r3th6yhciw | no test of the skipped sweep; the fall in error share is not measured |
| p-rzfmd4ggov | no score-level test with concurrent appends |

## Follow-ups

| Follow-up | Owner | Due | Row |
|---|---|---|---|
| Criterion 8: `linkDelay` of `events status` on each of two activated machines, p95 within 5 s over at least 100 events | supervisor | 2026-12-29 06:28 UTC, 24 hours after the first activation on `fg-server2` | to be opened at close |
| Git pace to 30 minutes | supervisor | `p-67622caw26` closed | to be opened at close |
| Ledgers off git, one at a time | supervisor | `p-afz72h3hic` done, the pace switch, 48 h of a steady link | to be opened at close |
| Lock holds measured over 24 hours | the row's own | 24 hours after activation | `p-7a5iu2ferg` |

## Named debt

1. **Red-team N5** (part of `[core]` criterion 11): a ledger pruned and put back on git is skipped with
   `store-ledger-pruned`, not marked lossy. Nothing is half pushed. Open item 1, dropped by the owner's impact filter.
   The owner accepted on 2026-12-27 that criterion 11 closes without it. Row `p-afz72h3hic`; no project turns retention
   on before that row is done.
2. **Boundary-map L6:** the store's messages still name `fgos doctor --fix`.
3. **Boundary-map M5:** `backlog_door.rs` borrows the store's `sha256`.
4. **Boundary-map M6:** the documentation registry does not say its answer is incomplete while a closed gap exists.
5. **Floor between a start and a give back (G4):** the replay on real stores does not go red when the floor merge is
   broken; the unit proof of the kept rows does.
6. **N1:** its only proof is the model package, which hangs rather than fails when the fix is removed.
7. **Weak proofs.**
   - Criteria 1, 15, 16: figures from a loaded host, never an idle one; no `read-cost` output file in this directory;
     growth measured on synthetic data with a stand-in fold.
   - Criterion 5: proven on a driven clock with one machine; the sends in `apps/fgos/src/wiring/message_bus/send.rs`
     push outside the pace and are not in that test.
   - Criterion 6: the stalled-peer test drops messages and reads no lock.
   - Criterion 12: nothing asserts that A was still behind while B wrote.

Items 2 to 7 get one shared row at close.

## What changed beyond the plan's text

- `events rebuild`, the code `store-schema-unknown`, three retired config keys (`acceptance.md`, surface table).
- Found by the integration phase and fixed: a clone with no database dropped a floor sent to it; a documentation write
  gave up because unrelated events arrived; a test needed the machine id of the machine that ran it.
- Stored events are no longer re-validated on every read (performance fix of open item 14); they are checked when written
  and when received.
