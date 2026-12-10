# Doctor time: fixes and estimate

The "after" column is an **estimate** from the bisect and the code, not a measurement: the producer cannot run the
activated release. The lead re-measures after the release that carries this change and replaces the estimate.

Before: mean 51.5 s wall, 1.27 GB peak, `doctor-measure.md`. Goal: 12 s.

## Fixes made

`delivered-not-on-trunk` (`src/setup/registrations.mjs`): one `for-each-ref refs/heads/fgw/` through the Git port
(`listBranches`) names the branches that exist. Only delivered items that own a branch go on to
`unmergedDeliveries`, and when none does the row passes without calling it. Before, each work item cost one Git run
to look for a branch that was not there. The verdict is unchanged: an item with no local branch was already skipped.
The row stays: `fgw/<id>` branches still have live producers (`src/runner/worktree.mjs`,
`packages/execution/checkout/src/work_create.rs`, the merge verbs), so retiring it was rejected.
The doctor run now carries an optional `gitInspect` port so the proof can count Git runs.
Owning proof: `test/setup/checks.test.mjs`, "the delivered-not-on-trunk check runs a bounded number of git commands
however many work items there are"; the verdict tests do not see cost.

## Not fixed in the footprint

`event-store-machine-id` (22.8 s): the cost is `diagnostics::status`, not the row. `event-store-incidents` reads the
same snapshot through the shared `Context::status()` cache, so reading `machineRefShared` separately inside the row
would add a second walk of the mirror tip and the incidents row would still pay for the whole snapshot: the cost
moves, it does not go. Removing it needs the status function itself to do less (walk and verify each event ref
once instead of in discovery, again in the stream reads and a third time for the mirror). That file is outside the
footprint: `packages/event-store/rust/src/diagnostics.rs` (and `walk.rs` if a verified-walk memo is added), listed in
needsWrites for a widening. I did not edit a row to hide the cost, and I did not add the in-row read.

`event-store-open-root` (4.1 s): the cost is `diagnostics::facts` inside `build_context`, again in the event-store
crate. Nothing in `apps/fgos/src/wiring/doctor/` can lower it except skipping the second `facts` call, which already
happens when the remote is `origin`.

## Estimate per row

| row | before | estimate after | basis |
|-----|--------|----------------|-------|
| event-store-machine-id | 22.8 s | 22.8 s | unchanged: needs `diagnostics.rs` |
| delivered-not-on-trunk | 5.9 s | under 0.5 s | one Git run instead of one per item; the work view stays shared with other rows |
| event-store-open-root | 4.1 s | 4.1 s | unchanged: needs `diagnostics::facts` |
| all other rows | about 18 s | about 18 s | not touched |

Estimated wall about 45 s, so the 12 s goal is **not** reached. The next causes for the owner, in order:
the event-store status snapshot (22.8 s, about 50 % of the remainder), the context facts (4.1 s) and
`git-repository-config` (3.1 s). Reaching 12 s needs the status work in the event-store crate; this is debt-ok
(criterion 8) and the goal is unchanged.

## Verify

`npm test -- test/setup/checks.test.mjs`: 19 pass. `cargo test -p fgos doctor`: 198 pass, 7 fail, all seven in
`wiring::doctor::confinement` (stranded-store and dead-process-home rows); no Rust file was changed, so these are
not caused by this change (the sandbox here cannot run the real confinement); the lead's gate run should confirm.
