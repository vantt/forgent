---
id: p-hjuv72ytaa
title: "Flaky test: event-store status test fails its temp directory cleanup with ENOTEMPTY and can stop a release"
status: proposed
priority: P2
area: event-store
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-17
createdBy: supervisor:fgos-4e33@fg-server2
---

# Why

Test 'status identifies deferred predecessors explicitly and exports no deferred event' (test/event-store/verbs.test.mjs:72) failed in test shard 3/5 of Release run 50118193863 on commit a47fadb46f (v0.2.0-rc.41); the same shard passed in CI run 50118184490 on the same commit. The error is ENOTEMPTY from fs.rmSync in the after hook of test/event-store/phase07-fixture.mjs:15, so the cleanup failed, not an assertion of the test. The Linux test job went red because of it.

# Done when

What still writes into the fixture directory after the test body ends is named and waited for or stopped before the cleanup, and the file test/event-store/verbs.test.mjs passes 20 runs in a row under load.

# Notes

Seen once, on a GitHub Ubuntu runner, 2026-12-18. The process that wrote during the cleanup was not identified. Adding retries to rmSync alone would hide that process. Log: gh api repos/{owner}/{repo}/actions/jobs/154533203163/logs --allow-escape-sequences.
