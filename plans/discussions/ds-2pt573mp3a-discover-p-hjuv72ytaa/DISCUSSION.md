---
id: ds-2pt573mp3a
title: "Discovery: Flaky test: event-store status test fails its temp directory cleanup with ENOTEMPTY and can stop a release"
status: settled
source:
  - p-hjuv72ytaa
created: 2026-12-24
case: wf-run-1798098994372-5f0f80e9
---

# Discovery: Flaky test: event-store status test fails its temp directory cleanup with ENOTEMPTY and can stop a release

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The process writing into the fixture after the test body is the detached `events sync --opportunistic --dir <temp>/repo` child. A status or export call that is not dispatched and finds a publish due starts it; it writes sync.json and more under the fixture's repo and state root. The rc.41 fixture removed the directory without waiting. Commit 1a10198bb4 added the wait, so what is left is to confirm the 20 runs under load and change code only if they fail. This attribution comes from reading the code, not from observing the failed run.

## 4. Quyết định đã chốt

**D1**

> Do not add rmSync retries as the fix; the fixture already waits for the named child (waitForSealChildrenOf).

**D2**

> Treat the item as already fixed on main by 1a10198bb4 unless the loop reproduces ENOTEMPTY.

**D3**

> Run the proof with FGOS_DISPATCH_DEPTH unset: a dispatched call never starts the sync child, so a run inside a worker proves nothing.

## Hand-off

**Outcome (the item as written)**

> Flaky test: event-store status test fails its temp directory cleanup with ENOTEMPTY and can stop a release
> 
> 
> # Why
> 
> Test 'status identifies deferred predecessors explicitly and exports no deferred event' (test/event-store/verbs.test.mjs:72) failed in test shard 3/5 of Release run 50118193863 on commit a47fadb46f (v0.2.0-rc.41); the same shard passed in CI run 50118184490 on the same commit. The error is ENOTEMPTY from fs.rmSync in the after hook of test/event-store/phase07-fixture.mjs:15, so the cleanup failed, not an assertion of the test. The Linux test job went red because of it.
> 
> # Done when
> 
> What still writes into the fixture directory after the test body ends is named and waited for or stopped before the cleanup, and the file test/event-store/verbs.test.mjs passes 20 runs in a row under load.
> 
> # Notes
> 
> Seen once, on a GitHub Ubuntu runner, 2026-12-18. The process that wrote during the cleanup was not identified. Adding retries to rmSync alone would hide that process. Log: gh api repos/{owner}/{repo}/actions/jobs/154533203163/logs --allow-escape-sequences.

**Verify command**

> for i in $(seq 1 20); do env -u FGOS_DISPATCH_DEPTH node scripts/run-tests.mjs test/event-store/verbs.test.mjs || exit 1; done

**Evidence**

> apps/fgos/src/invocation_doors.rs:82 - the end trigger spawns the sync child when outcome.sync_due
> apps/fgos/src/invocation_doors.rs:92 - the child is `events sync --opportunistic --dir <main>`, started detached at line 107
> packages/event-store/rust/src/lifecycle.rs:157 - sync_due is decided only when the call is not dispatched
> packages/event-store/rust/src/lifecycle.rs:73 - with no earlier attempt a publish is due, so a new fixture repository qualifies
> packages/host-runtime/contracts/command-routes.json:591 - `events` opens the store, and only seal and `sync --opportunistic` count as Event Store children
> packages/event-store/rust/src/sync.rs:307 - the opportunistic child writes sync.json under the store before any network work
> test/event-store/phase07-fixture.mjs:18 - the after hook now calls waitForSealChildrenOf(temp) before rmSync
> test/helpers/process-tmp-root.mjs:42 - the wait matches ` events seal|sync ` processes that name the fixture root or hold their state root in it
> git log 1a10198bb4 (2026-12-21) - it replaced `t.after(() => fs.rmSync(...))` and is the only change to phase07-fixture.mjs between a47fadb46f (2026-12-18, v0.2.0-rc.41) and itself

Source: p-hjuv72ytaa

discussion: settled
