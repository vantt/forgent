---
id: ds-v3dqhv57bb
title: "Discovery: A release run fails checks when its cargo cache is pruned under it mid-run"
status: settled
source:
  - p-2iiybjxz35
created: 2026-12-24
case: wf-run-1798083584448-a1348c52
---

# Discovery: A release run fails checks when its cargo cache is pruned under it mid-run

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The work is still needed. `trim_land_target` trims the release cargo cache from three fgOS paths and never looks at the release lock; its only guards are the trunk merge slot and a point-in-time in-use check. A handle held per recipe step (and a later running-cargo check) narrows the failure but leaves gaps between steps and between the in-use check and the deletion. Plan 261222-1831 explicitly left the lock refusal to this row. `targets --reap` never runs `cargo clean` on the release target. So the change is: keep or defer the release cache's trim while the release lock is held, and prove it.

## 4. Quyết định đã chốt

**D1**

> Scope is fgOS's own doors (keeper reap and below-floor trim, `worktree targets --reap`, the trim after `worktree remove`); a `cargo clean` typed by hand cannot be blocked by these doors (assumption from the code, not an owner decision).

**D2**

> Only the release cache is deferred; the land, seat and head caches keep their current trim.

**D3**

> How the trim consults the lock is left to planning. Holding the release lock through a trim would make a release request arriving then answer `release-in-progress`, so the plan must handle that race, not only probe once.

**D4**

> The merged row p-zxccxoyqpj (trim deletes a release check's test binaries) is largely covered by the step handle and plan 261222-1831; `release check` takes no release lock, so the lock rule alone does not cover it and those protections must stay.

**D5**

> The cause of the 2026-12-08 failure is not proven to be the trim; the Done-when does not depend on it.

## Hand-off

**Outcome (the item as written)**

> A release run fails checks when its cargo cache is pruned under it mid-run
> 
> 
> # Why
> 
> Release c-2794325 (2026-12-08 23:03 +07) failed checks-failed with cargo exit 101 because a test binary it had just built was gone (never executed: No such file or directory). Its release cargo cache shrank from 54 to 39 GiB during the run, at 99% disk. A sweep or another cargo clean removed files under a live release, so one hour of gate time ended in a false failure.
> 
> # Done when
> 
> No sweep, reap or cargo clean touches the release cargo cache while a release run holds the release lock, and a proof shows a prune refused or deferred while the lock is held.
> 
> # Notes
> 
> Help event a982b21f7e5af84a. Log at .fgos/runtime/head-tickets/supervisor-forgent/c-2794325-1796745815335.log, end of file. Related: p-ljaclc576t (reap of head targets), owner question q-3wm4sam6dg (disk).

**Verify command**

> bash -c 'set -o pipefail; cargo test -p fgos release_lock | grep -E "test result: ok\. [1-9]"'

**Evidence**

> .fgos/runtime/head-tickets/supervisor-forgent/c-2794325-1796745815335.log:45632 - cargo test failed because fgos_agent_protocol's test binary under release/cargo-target was gone (never executed, os error 2)
> apps/fgos/src/wiring/worktree.rs:383 - trim_land_target trims the land, release, seat and head caches; :401 takes only the land merge slot; :432 trims with in_use_by_process; no release lock
> apps/fgos/src/wiring/worktree.rs:638 - `worktree targets --reap` also runs trim_land_target; :697 so does a delivered worktree removal
> apps/fgos/src/wiring/supervision.rs:2702-2713 - every keeper run does reap-targets (so the trim); below the disk floor it trims again
> packages/run-supervisor/rust/src/head_request.rs:4569 - ReleaseLock is an exclusive non-blocking lock on .fgos/runtime/release/lock, private to run-supervisor; :4664 and :4719 hold it for the whole release run
> packages/run-supervisor/rust/src/head_request.rs:2749-2757 - the release target is held open by a handle that recipe_command returns per step, so nothing holds it between steps
> packages/distribution/rust/src/targets.rs:238 - reap keeps the release target and never cargo-cleans it; :489 in_use_by_process is a point-in-time snapshot; :430 is the only busy refusal in the trim
> plans/261222-1831-kept-build-caches-are-marked-and-trimmed/plan.md:94 - refusing a prune while the release lock is held is left to p-2iiybjxz35
> packages/run-supervisor/rust/tests/head_request.rs:2370 - the existing proof covers only the open handle while a release check step runs, not the release lock
> apps/fgos/tests/supervision_verbs.rs:858 - the keeper trim wiring tests skip under the fgOS gate, so the new proof must be one that runs there

Source: p-2iiybjxz35

discussion: settled
