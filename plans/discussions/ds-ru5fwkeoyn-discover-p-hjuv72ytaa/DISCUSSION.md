---
id: ds-ru5fwkeoyn
title: "Discovery: Flaky test: event-store status test fails its temp directory cleanup with ENOTEMPTY and can stop a release"
status: settled
source:
  - p-hjuv72ytaa
created: 2026-12-24
case: wf-run-1798099081765-e1ca751a
---

# Discovery: Flaky test: event-store status test fails its temp directory cleanup with ENOTEMPTY and can stop a release

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The test's `events status` and `events export` calls open the store, so each command's end trigger can start a detached `fgos events sync --opportunistic` child when a publish is due (none attempted yet, default interval 300 s), even with no remote. That child writes into the fixture repository after the calling command has exited. At the failing commit a47fadb46f the fixture removed its directory without waiting. Current main waits through waitForSealChildrenOf(temp) before rmSync (1a10198bb4), so no new mechanism is needed; the work left is to run the 20-run proof under load and close. The attribution is read from the code, not observed in a process trace, and the CI log was not read.

## 4. Quyết định đã chốt

**D1**

> Do not add rmSync retries; the wait for the sync child already in the fixture is the fix.

**D2**

> If a proof run still fails with ENOTEMPTY, look first at the silent returns of waitForSealChildrenOf (process door not loaded, scan throwing, a view with no identity tuple, the 20 s deadline).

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

> bash -c 'for j in $(seq $(nproc)); do yes >/dev/null & done; trap "kill $(jobs -p | tr "\n" " ")" EXIT; for i in $(seq 20); do node scripts/run-tests.mjs test/event-store/verbs.test.mjs || exit 1; done'

**Evidence**

> test/event-store/verbs.test.mjs:72 - the test runs `events status` then `events export` through the host binary against a fixture with no remote
> packages/host-runtime/contracts/command-routes.json:591 - `events` has store open; only `seal` and `sync --opportunistic` are event-store children, so status and export run the end trigger
> apps/fgos/src/invocation_doors.rs:82 - a due publish starts the detached sync child; line 107 spawns it with fgos_process::spawn_detached
> packages/event-store/rust/src/lifecycle.rs:69 - a publish is due when none was attempted yet; line 157 decides it at the end of a command that is not dispatched
> packages/event-store/rust/src/sync.rs:307 - the opportunistic sync writes sync.json, then seals every stream, then writes sync.json again at line 561
> test/event-store/phase07-fixture.mjs:19 - main waits for seal and sync children of the fixture directory before rmSync
> test/event-store/phase07-fixture.mjs at a47fadb46f (git show) - the after hook is a bare fs.rmSync with no wait
> commit 1a10198bb4 - committed 2026-12-21, after a47fadb46f (2026-12-18); it adds the wait and is on main
> test/helpers/process-tmp-root.mjs:51 - the wait is bounded to 20 s and returns silently when the process door is missing or the scan throws

Source: p-hjuv72ytaa

discussion: settled
