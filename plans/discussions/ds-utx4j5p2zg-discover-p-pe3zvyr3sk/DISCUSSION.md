---
id: ds-utx4j5p2zg
title: "Discovery: The release gate's npm test times out under concurrent lead load even after the full-gate-under-load plan closed"
status: settled
source:
  - p-pe3zvyr3sk
created: 2026-12-24
case: wf-run-1798106485654-91af76d9
---

# Discovery: The release gate's npm test times out under concurrent lead load even after the full-gate-under-load plan closed

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The last release tickets found with an npm test timeout date from 2026-12-10. The recipe now runs `fgos coding test run --only node` and `--only rust`, each step may run 90 minutes, and release runs on 2026-12-24 returned verdicts in 21 to 30 minutes. The remaining work is to confirm that three consecutive verdicts ran with two leads and their workers live (not yet proven for every run), then link those ticket ids in the row and close it through a thin plan.

## 4. Quyết định đã chốt

**D1**

> Read the done-when's 'npm test step' as the recipe's current Node check step; the npm test command was replaced.

**D2**

> No new mechanism: plan 261213-0816-stop-self-congestion (done) queued heavy runs and made the gate seat wait, and kept this row open; the remaining work is proof and record.

**D3**

> Candidate consecutive runs: c-3338451-1798071466330 (released), c-2843410-1798074059094 (checks-failed on rust tests), c-1939679-1798076194630 (released). A red check is a verdict. The plan must confirm lead load for each, or measure fresh runs under load.

**D4**

> The release run waiting for the gate seat (c-2398306-1798094987310, 11942s in the ticket as read) is seat contention, not an npm test timeout; keep it with p-2luzfkxkgd, outside this row.

## Hand-off

**Outcome (the item as written)**

> The release gate's npm test times out under concurrent lead load even after the full-gate-under-load plan closed
> 
> 
> # Why
> 
> Release tickets c-1513492-1796701433716 and c-1307704-1796705507728 (2026-12-08) and c-2598817-1796802055030 (2026-12-09, 30 min, 3 leads live) all ended check-not-run because the recipe's npm test --test-concurrency=6 timed out. Plan 261208-1033-full-gate-green-under-load is done, but the gate still gives no verdict while leads run, so no release ships while work is in flight.
> 
> # Done when
> 
> A release run started while two leads and their workers are live finishes its npm test step within the recipe timeout and returns a verdict in three consecutive runs, or the recipe bounds the step to host load with a named cause; ticket ids are linked in this row.
> 
> # Notes
> 
> Evidence: plans/reports/supervisor-261208-1142-wake-drain.md, plans/reports/supervisor-261208-1224-wake-drain.md, help event ca9f55dcbb646bd7. Related: p-ibbgkehpsx (shared build cache for the release check checkout), p-vyzy7isj3z.

**Verify command**

> f=$(ls plans/backlog/p-pe3zvyr3sk-*.md) && grep -q 'c-3338451-1798071466330' "$f" && grep -q 'c-2843410-1798074059094' "$f" && grep -q 'c-1939679-1798076194630' "$f"

**Evidence**

> plans/backlog/p-pe3zvyr3sk-the-release-gate-s-npm-test-times-out-under-concurrent-lead-load-even-after-the-full-gate-under-load-plan-closed.md:19 - done-when asks for three consecutive verdicts with two leads and workers live, or a bounded step with a named cause
> .fgos/runtime/head-tickets/supervisor-forgent/c-413125-1796882963352.json:1 - latest timeout ticket found: npm test -- --test-concurrency=6 timed out, 2026-12-10
> .fgos/config.yaml:470-490 - release checks are now `fgos coding test run --only node` and `--only rust`, with no npm test and no fixed concurrency
> packages/run-supervisor/rust/src/head_request.rs:2463 - RELEASE_STEP_TIMEOUT is 90 minutes
> plans/261213-0816-stop-self-congestion/plan.md:10-11 - the done plan keeps p-pe3zvyr3sk open
> plans/261213-0816-stop-self-congestion/plan.md:106-111 - heavy test runs share one full-suite lock and the release gate seat waits instead of failing
> .fgos/runtime/head-tickets/supervisor-forgent/c-3338451-1798071466330.json:1 - released, 00:17 to 00:44 UTC 2026-12-24
> .fgos/runtime/head-tickets/supervisor-forgent/c-2843410-1798074059094.json:1 - checks-failed with named rust tests, 01:00 to 01:22 UTC
> .fgos/runtime/head-tickets/supervisor-forgent/c-1939679-1798076194630.json:1 - released, 01:36 to 02:04 UTC
> plans/reports/supervisor-261224-0844-wake-forgent-events-and-release.md:13 - two leads live (both parked on questions) around the c-1939679 run; load for the other two runs is not confirmed
> .fgos/runtime/head-tickets/supervisor-forgent/c-2398306-1798094987310.json:1 - a release run waiting on the busy gate seat

Source: p-pe3zvyr3sk

discussion: settled
