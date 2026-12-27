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
