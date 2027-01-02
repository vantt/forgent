# The rows of the discussion's §6.11: evidence, or what remains

Written by phase 23, 2026-12-27. "Shown" means a test or a measurement on the merged branch; "live" means only an
activated release can show it. No backlog state was written. More detail per row: `backlog-sweep.md`.

| Row | Evidence | Remains |
|---|---|---|
| p-kwhf2xc2mi, p-r2x5lpgkpv | Events taken live in the database; a missing or rewound mirror is named and stops no read (`store/open/tests/door.rs`); the queue warns instead of refusing; a lost writer can be declared | The cause of the ref deletion was never found; no check in the release recipe (dropped by the owner's filter) |
| p-wm4hdcucmu | The `store-incidents` doctor row counts deferred and missing events (`apps/fgos/src/wiring/doctor/store.rs`) | Nothing |
| p-dii7rycmes | `events declare-lost`; `store/open/tests/lost_writer.rs` | Nothing |
| p-rh3lqhotp2 | The score is written by one conditional write with no retry limit; `store/open/tests/conditional_write.rs` | Nothing |
| p-rzfmd4ggov | The verdict is printed before the score is kept (`domains/coding/rust/src/authority/verb.rs`) | Another failure of that write still exits 1; no concurrent-append test at score level |
| p-7a5iu2ferg, items 1 to 3 | Under the store's lock only newer events are read (`apps/fgos/src/wiring/backlog_host.rs`); a release with the claim ref gone records the fact (`apps/fgos/tests/backlog_door.rs`) | Kept rows are still loaded under `work-item-record`; holds over 10 s have no named cause; live measure. Row stays open |
| p-r3th6yhciw | The claim sweep takes its own lock with a 500 ms wait and leaves it to the next tick (`apps/fgos/src/wiring/supervision.rs`) | No test of the skip; live error share not measured |
| p-v7kgptar2o | `events export` needs `--stream` or `--since` (`apps/fgos/src/wiring/events.rs`) | A bounded export still builds its output in memory |
| p-cp5ucx45gk | `fgos-questions` depends on `fgos-store-core` only; the authority check shows no violation in it | Nothing |
| p-7ixrgeamjh | Half: a write does not wait on git | The inventory and cleanup verdicts stay in the row |
| p-psb6nbdcin | Presence has its own lock `presence-ref` | The late report itself is identity and supervision work; stays in the row |
| p-nga3o36bfv | The tests went with `packages/event-store`; what they guarded is the store's own tests now | Nothing |
| p-htafr6t4nz | The test is deleted; new child waits have a 60 s deadline | Nothing |
| p-hjuv72ytaa | The fixture waits for detached children (`test/store/host-fixture.mjs`) | The cause is inferred; 20 runs under load not done |
| p-mg74o2g2lf | Its store test is deleted | The keeper and documentation-scan tests are outside the Store; row stays open |
| p-lkankv25yz | The lock refusal names the holder; the two named tests stayed green under load | `run-tests`, the canary, `git_wal_activation_gate`, the receipt deadline and Windows were not run. Row stays open |
| p-hmx2bqbepf | None: the census test is a Git census, not a store path | Not closable by this plan (dropped by the owner's filter) |
