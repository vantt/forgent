# Closing report of the Store plan (phases 1-21 and 24, then integration)

2026-12-27, branch `store-fast-front/p6`. Nothing is pushed or landed. `fgos coding verify` and `fgos coding test run`
were not run: the closing gate and the land are still to do.

Evidence: `acceptance.md`, `red-team-coverage.md`, `rows-evidence.md`, `open-items.md` (outcomes), `backlog-sweep.md`.

## Checks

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

## Follow-ups

| Follow-up | Owner | Due |
|---|---|---|
| Criterion 8: `linkDelay` of `events status` on two activated machines (p95 under 10 s) | supervisor | 24 hours after the release that carries the plan is activated |
| The release rehearsal with the previous release on one of three machines (open item 21) | release recipe | before that release |
| Open item 28 | the next release | with the release |
| One `fgos doc` admission of the store documentation | lead of the land | at land |

## Named debt

1. **Red-team N5** (part of `[core]` criterion 11): a ledger pruned and put back on git is skipped with
   `store-ledger-pruned`, not marked lossy. Nothing is half pushed. Open item 1, dropped by the owner's impact filter.
2. **Boundary-map L6:** the store's messages still name `fgos doctor --fix`.
3. **Boundary-map M5:** `backlog_door.rs` borrows the store's `sha256`.
4. **Boundary-map M6:** the documentation registry does not say its answer is incomplete while a closed gap exists.
5. **Floor between a start and a give back (G4):** the replay on real stores does not go red when the floor merge is
   broken; the unit proof of the kept rows does.
6. **N1:** its only proof is the model package, which hangs rather than fails when the fix is removed.
7. Figures of criteria 1, 15 and 16 come from a loaded host.

The owner accepted item 1 on 2026-12-27: criterion 11 closes without N5. Backlog row `p-afz72h3hic` carries it; it is
built after the Store is released, and no project turns retention on before that row is done.

## What changed beyond the plan's text

- `events rebuild`, the code `store-schema-unknown`, three retired config keys (`acceptance.md`, surface table).
- Found by the integration phase and fixed: a clone with no database dropped a floor sent to it; a documentation write
  gave up because unrelated events arrived; a test needed the machine id of the machine that ran it.
- Stored events are no longer re-validated on every read (performance fix of open item 14); they are checked when written
  and when received.
