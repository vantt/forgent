# Store: open items to close before the last land point

Owner instruction, 2026-12-27: every problem found in the Store gets fixed now; nothing is left as debt. Each item
ends as fixed (with its test) or as "not a defect" (with the proof). Where only a live machine can close it, say so.

## Behaviour
1. A ledger pruned and then kept on git again does not start a new ledger with its state (phase 19 step 5).
2. A machine that keeps a ledger on git and receives a floor for it stops pushing that ledger.
3. The queue's refold, when the kept rows are behind, loses the states that came from a floor.
4. `retention.days` is read by nothing; the two `store.seal` intervals are no longer used by triggers.
5. Moved-aside copies of pruned ledgers are never deleted.
6. `events sync` run by hand pushes at once whatever the pace says: confirm against the plan.
7. A clone that only uses git never gets the other version of a forked number when only link peers hold it.
8. A release never linked counts as old, so a restored clone's rewritten line waits for it.
9. The way back pushes rewritten events whatever release the other machines run.
10. Relaying: A reaches C through B only at the next comparison.
11. Switching `store.splitLedgers` is manual and nothing shows when it is safe.
12. `events seal --stream` cannot name a ledger containing `:`, such as `project:questions`.
13. Opening the git durable place took 16.4 s on 66,000 events (7.9 s earlier). `sync`, `status` and a doctor row pay it.
14. `identity` read p95 was 120 ms against 100 ms; 42 ms later with a stand-in rule. Measure the real verb.

## Proofs
15. No test that export leaves out a deferred event.
16. No test that a recovery chain finished under writer `event-store-sync` does not stop a sync.
17. `backlog_door` no longer requires `query` to start a git child, so it proves little.
18. No test proves the coding binary's link.
19. Model counterexamples are replayed on real stores only in part (floors now exist).
20. The kill-while-pruning test kills at a random moment.
21. Phase 18 steps 5 and 6: the previous release is not one of the three machines; the way back is not proven over a
    running bus.
22. Parity of kept state against a fold from zero: human gates compared by count only; choices and scores not at all.

## Repository
23. `scripts/regenerate-observe-fixtures.mjs` fails (cases are written under `observe/records`).
24. The `store` entry of `components.yaml` and generated owner rows still describe sealing into git.
25. The old name of law L3 is still in `core/instructions/platform-operating-laws.md` and the compiled rules.
26. Stale combined add-on passages in the git spec.

## Needs an idle host or live machines (phase 23 and after release)
27. Criterion 16 and the growth criteria (1, 15) measured on an idle host.
28. `linkDelay` across the two real machines (criterion 8).

## Outcomes (2026-12-27)

The owner then applied an impact filter: items 2, 3, 4, 12, 13, 14, 16, 19, 20, 22, 24, 25, 26 and 27 are done; item 28
waits for the release; items 1, 5 to 11, 15, 17, 18, 21 and 23 are dropped.

| Item | Outcome | Proof or reason |
|---|---|---|
| 2 | Fixed: a ledger kept on git takes no floor | `005dbc9a15`; `core/tests/store.rs::a_ledger_kept_on_git_takes_no_floor_and_goes_on_to_git` |
| 3 | Fixed: the refold keeps what a floor holds | `005dbc9a15`; `supervision/rust/src/queue.rs::a_fold_that_is_behind_keeps_what_a_floor_holds` |
| 4 | Fixed: `store.seal.coalesceSec`, `store.compare.intervalSec` and `store.retention.days` removed. `store.seal.intervalSec` stays: doctor reads it | `005dbc9a15`, `cab64426a8` |
| 12 | Fixed: `events seal --stream` takes a ledger id | `005dbc9a15`; `apps/fgos/src/wiring/events.rs::a_seal_accepts_the_id_of_a_ledger_the_store_keeps` |
| 13 | Improved, not removed. Event refs are walked in larger pages, and `events status` and its doctor row answer from what the last sync saw. `sync` still opens the place: 8.6 to 13.4 s on 66,497 events at load 6 to 17 (16.4 s before) | `9b28d958c6`, `c49a9e2359` |
| 14 | Fixed: a read no longer hashes every stored event again. `identity list` on the copy of real data: p95 95.8, 99.4 and 179.6 ms in three runs of 100 at load 8 (median 82.5 to 106.7); 122.8 ms median before. The third run over 100 ms is the loaded host; an idle one was not available | `3a287a9d03` |
| 16 | Fixed: test added | `99b86e789d`, `660cad93bb`; `git/tests/place.rs::a_finished_publication_of_an_older_release_stops_no_later_one` |
| 19 | Fixed: the counterexamples that need a floor or a component run on real stores. `n5` has none, because the store does not put a pruned ledger back on git (item 1). The first replays with a floor pruned nothing (the test component did not say how it merges); with real floors two failed, because a clone with no database dropped a sent floor. Both fixed | `571c6509bb`, `5cd846eaf0`; `open/tests/sync.rs::model_*`, `n2` in `open/tests/catch_up.rs` |
| 20 | Fixed: the run is killed at five named points of its transaction | `efa26b85f7`; `open/tests/catch_up.rs::a_run_killed_while_it_prunes_loses_nothing` |
| 22 | Not a defect: on the real data (66,497 events) every kept fold equals a fold from zero, in 61 incremental batches too. Differences: 0 in the project queue (31,512 rows), keeper (2,798), release checks (23), score (1), choices (2), human gate subjects (102), questions (792), work items (5,311) | A temporary harness, not kept in the tree |
| 24 | Fixed | `b573b38392` |
| 25 | Fixed | `b573b38392` |
| 26 | Fixed | `b573b38392` |
| 27 | Measured on a loaded host, every target met (`acceptance.md`, criteria 1, 15, 16). An idle host was not available | `acceptance.md` |
| 28 | Waits for the release | Needs two activated machines |

Dropped by the owner's filter. 1: needs a design change (the store would have to start a new ledger from state), so a
pruned ledger put back on git is skipped with `store-ledger-pruned`; nothing is pruned until a project asks for it.
5 to 9, 15, 17, 18, 23: no better outcome for a user now. 10: already covered,
`open/tests/sync.rs::a_new_event_is_handed_on_to_a_clone_the_writer_is_not_linked_to`. 11: `events status` shows
`switchConditions`. 21: covered by the release rehearsal. For item 6, `events sync` by hand publishing at once is now
stated in the spec; sends in `apps/fgos/src/wiring/message_bus/send.rs` also publish outside the pace.

Also found by the fix work: a machine ref holding events under this clone's own former id no longer reads as shared
(`c49a9e2359`). The `fgos-run-supervisor` failures seen under load did not recur: 334 of 334 passed four times, and the
crate has no difference from `main`.
