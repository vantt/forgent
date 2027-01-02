# Acceptance criteria: result, proof and commit

Phase 23, 2026-12-27, branch `store-fast-front/p6`. `fgos coding verify` and `fgos coding test run` were not run.
"Workspace" means `cargo test --locked --workspace --no-fail-fast` (numbers in `closing.md`). The host was never idle
(load 6 to 17 on 24 cores): a target met under load counts as met.

| # | Result | Proof |
|---|---|---|
| 1 | Met | `read-cost --from <this repository>` (read only, 66,497 events): open plus open entries p95 55.4 ms (`project`, 29,679 rows), 68.2 ms (`project:identity`, 7,010 rows), at most 84.8 ms (`work-item`). `read-cost 20000`: 5.9 ms at 20,000 closed entries, 5.4 ms at 40,000. The `identity list` verb end to end: p95 95.8 and 99.4 ms in two runs, 179.6 ms in a third under load |
| 2 | Met | `store/open/tests/kept_state.rs` (workspace) |
| 3 | Met | `apps/fgos/tests/store_link.rs`; `store/open/tests/sync.rs` (workspace) |
| 4 | Met | `store/sqlite/tests/kill.rs` (workspace) |
| 5 | Met | `store/open/tests/git_pace.rs::a_day_of_writes_with_a_healthy_link_pushes_at_most_48_times_one_commit_each`. The pace is off until a project turns it on (`store.sync.paceByCopies`) |
| 6 | Met | `open/tests/transfer.rs::no_lock_of_the_store_is_held_while_a_sync_waits_for_the_origin`, `open/tests/git_pace.rs` (stalled origin), `open/tests/sync.rs::slow_far_side_delays_no_write_and_loses_nothing`. The plan named a file `slow_far_side.rs`; the proof is a test of that name |
| 7 | Met after a fix found by this phase | `open/tests/catch_up.rs`; `open/tests/sync.rs::model_floors_placed_apart_...` (a new clone takes floors; `5cd846eaf0`) |
| 8 | Not proven: live | `linkDelay` of `events status` on two activated machines. Owner of the live proof: the supervisor |
| 9 | Met | `test/architecture.test.mjs` (node suite) |
| 10 | Met | `split-parity` on a copy of real data: 66,497 events, 48,449,182 bytes, byte for byte equal |
| 11 | **Met but for one finding** | `red-team-coverage.md`. N5 is not built: a ledger pruned and put back on git is skipped with a warning |
| 12 | Met | `apps/fgos/tests/store_link.rs::a_second_project_stays_off_the_third_machine_and_two_clones_of_one_never_mix_numbers` |
| 13 | Met | `store/core/tests/no_project.rs` |
| 14 | Met | `core/tests/ports.rs` and `git/tests/place.rs` (one suite, both places); `open/tests/ledger_mix.rs` (added by this phase); `test/architecture.test.mjs` |
| 15 | Met | `read-cost 20000`, figures of criterion 1; SQL boundary in `test/architecture.test.mjs` |
| 16 | Met | `sqlite/tests/eight_writers.rs` in a release build, three runs: longest write 136, 131, 143 ms, and at the end (load 15) 180, 753, 218 ms; parity as criterion 10. A debug build at load 35 took 1874 ms |
| 17 | Met | `open/tests/lost_writer.rs` |
| 18 | Met for the store; one caller fixed by this phase | `open/tests/conditional_write.rs`; the documentation registry no longer gives up because unrelated events arrived |
| 19 | Met | `rows-evidence.md` |
| 20 | Met | `test/store/old-name.test.mjs`, `packages/config/rust/tests/store_section.rs` |

## Upgrade, way back and the previous release (phase steps 4 and 5)

- `previous_release` (ignored tests) against a copy of release `9ec79683`: 2 passed. The previous release refuses the
  converted clone, works again after the way back, and reads a rewritten event once while it is not published.
- Conversion, carried commits, events that came only over the link and the way back: `open/tests/conversion.rs`,
  `git/tests/place.rs` (workspace).
- A whole `fgctl upgrade` of a previous-release project in scratch was run by phase 12
  (`phase-12-261227-0537-old-paths-and-trial.md`), not again here. It takes two upgrades per clone.
- Step 5, the previous release as one of the three machines: not run (open item 21, dropped: the release rehearsal
  covers it).

## Public surface against the plan's table

Compared with `4a2d267aa1`.

| Difference | In the table |
|---|---|
| `events declare-lost`, `events revert-conversion` | yes |
| `events rebuild` | **no**: added to fix a review defect (a lost or damaged database had no way back) |
| `events export` needs `--stream` or `--since` | yes |
| `events seal --stream` takes a ledger id | **no**: open item 12 |
| `events status` gains fields | yes |
| New codes `store-not-converted`, `store-moved` | yes |
| New code `store-schema-unknown` | **no**: a database of a newer release is not taken for a damaged one (review fix) |
| Config `store.sync.paceByCopies`, `aloneIntervalSec`, `linkDownIntervalSec`, `linkDownAfterSec`, `splitLedgers`, `ledgers` | yes |
| Config `store.seal.coalesceSec`, `compare.intervalSec`, `retention.days` retired | **no**: nothing read them (open item 4) |
| `store-lock-timeout` names the holder; a release with the claim ref gone records the fact | **no**: backlog rows |

## Boundary map, row by row

| Row | State | Where now |
|---|---|---|
| X2 | moved | each owner's `contracts/*event-streams*.json`; `test/architecture.test.mjs` "the store names no component" |
| X3 | moved | `packages/store/rust/git/src/legacy.rs` |
| X4 | removed; old promote events still read | `git/src/commit.rs:38`, `git/src/walk.rs:160` |
| X5 | split, behind `store.splitLedgers` | `supervision/rust/src/kept.rs:22`, `store/core/src/split.rs` |
| X6 | moved | `supervision/rust/src/release_check.rs` |
| L1 | moved | `apps/fgos/src/wiring/store_host.rs:32` hands the declarations in |
| L2 | moved | `apps/fgos/src/wiring/store_triggers.rs:117`; `store/core/src/pace.rs` |
| L3 | moved | `store/core/src/ports/mask.rs:4` |
| L4 | gone | no `.fgos/cache` in `packages/store` |
| L5 | moved | `store/git/src/legacy.rs` |
| L6 | **not moved** | the store's own messages still name `fgos doctor --fix`: `git/src/refspec.rs:8-12`, `open/src/identity.rs:217`, `open/src/history.rs:34`, `open/src/lock.rs:122` |
| X1 | moved | `claim-ref` `backlog_door.rs:1755`, `presence-ref` `presence.rs:20`, `mail-body-ref` `mailbox_body.rs:41` |
| Y1 | moved | `store_host.rs:117-122`; the entry's own `events.rs:340` and `store_triggers.rs:77` |
| Y2 | gone | no cache for a caller to place |
| Y3 | moved | kept state: `identity_log.rs:145`, `knowledge.rs:342`, `supervision/queue.rs:112`, `coding/authority/score.rs:131` |
| M1 | moved | the store says `missing` and `deferred`: `identity_log.rs:129`, `supervision/queue.rs:133` |
| M2 | moved | conditional write: `identity_log.rs:219`, `knowledge.rs:296`, `supervision/queue.rs:493`; the registry keeps a bounded retry for writes of its own kind |
| M3 | moved | `mailbox_ingest.rs:324` |
| M4 | gone | no `WalkMemo` |
| M5 | **partly** | address and platform come from the store's door (`mailbox_body.rs:106`, `init.rs:248`); `backlog_door.rs:1544` still borrows the store's `sha256` |
| M6 | the door says it; the registry does not act on it | `KeptState.incomplete`; `knowledge.rs` `kept` |
| G1 | moved | `packages/git/rust/src/families.rs:6`; owners declare theirs |
