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

## Event store status: each ref history verified once

`diagnostics::status` (`packages/event-store/rust/src/diagnostics.rs`) verified the same event-ref history several
times per snapshot: in stream discovery, again in the reader for the own ref and for its mirror, and once more for
`machineRefShared`. `walk::WalkMemo` (`walk.rs`) now keeps the result of a full-history verified walk for the
duration of one `status` call, keyed by repository, tip, machine and scope. Only successful walks are kept, so a walk
that fails runs again and fails the same way; walks that carry coverage or certified stops are never memoised. The
`status` output is unchanged for `wiring/events.rs`, `wiring/session_write_publish.rs` and
`wiring/doctor/event_store.rs`. Owning proof: `reader_review_regressions.rs`,
`a_status_snapshot_verifies_each_event_ref_history_once` (counts verified walks, not time; it says why no existing
test proves it).

Bisect, as walk counts (fixture: one own ref and its mirror at the same tip), measured by the proof test with the
memo switched off and on:

| stage of `status` | verified walks before | after |
|-------------------|----------------------|-------|
| total for one tip | 5 | 1 |

I did not time the stages on the real store: this sandbox cannot run the activated release and the main checkout's
store was not read, so there are **no wall-clock bisect timings**. The per-stage split above the total is not
measured either. A walk costs in proportion to history, so the walk part should fall by about the same ratio; the
lead's re-measure gives the real figure.

`diagnostics::facts` (`event-store-open-root`, 4.1 s) does not walk refs (Git floor probes, config and remote
reads), so it does not share this repeated walk; nothing was changed there and its cost remains.

## Estimate per row (estimate, not a measurement)

| row | before | estimate after | basis |
|-----|--------|----------------|-------|
| event-store-machine-id | 22.8 s | about 5-8 s | repeated walks cut to one; non-walk work in `status` unchanged |
| delivered-not-on-trunk | 5.9 s | under 0.5 s | one Git run instead of one per item |
| event-store-open-root | 4.1 s | 4.1 s | `facts` runs Git probes, no ref walk |
| all other rows | about 18 s | about 18 s | not touched |

Estimated wall about 28-31 s: the 12 s goal is **not** reached. Next causes, in order: the other rows (about 18 s,
led by `git-repository-config` 3.1 s), `event-store-open-root` (4.1 s) and the non-walk part of `status`. This is
debt-ok (criterion 8) and the goal is unchanged.

## Verify

`cargo test -p fgos-event-store`: all pass, including the new proof (it fails with 5 walks when the memo is off).
`npm test -- test/setup/checks.test.mjs`: 19 pass (previous unit). `cargo test -p fgos doctor`: 198 pass, 7 fail, the
same seven in `wiring::doctor::confinement` (stranded-store and dead-process-home rows) as before this change; they
exercise confinement, not event-store status, and the sandbox cannot run the real confinement. I did not run them at
origin/main; the lead's gate run should confirm.
