---
id: ds-6d7dy4q7vt
title: "Discovery: The release gate's npm test times out under concurrent lead load even after the full-gate-under-load plan closed"
status: settled
source:
  - p-pe3zvyr3sk
created: 2026-12-24
case: wf-run-1798106792774-494b632e
---

# Discovery: The release gate's npm test times out under concurrent lead load even after the full-gate-under-load plan closed

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The row's original command (npm test --test-concurrency=6) is no longer in the release recipe, and plan 261213-0816-stop-self-congestion added one heavy-run queue and a gate seat that waits. The release tickets read from 2026-12-22 and 23 show no Node step timeout. The remaining work is evidence: meet either branch of the Done when and link ticket ids. Lead liveness during those runs was not checked, so the three-run condition is not yet proven.

## 4. Quyết định đã chốt

**D1**

> Treat the current Node check (fgos coding test run --only node) as the successor of the row's npm test step.

**D2**

> A verdict counts whether the checks pass or fail, because the Done when asks for a verdict; red tests are not this row's timeout.

**D3**

> No new mechanism is indicated unless the measurement shows a step timing out, for example while waiting in the full-suite queue.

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

> node scripts/run-tests.mjs test/scripts/full-suite-queue.test.mjs test/scripts/run-tests.test.mjs

**Evidence**

> plans/backlog/p-pe3zvyr3sk-the-release-gate-s-npm-test-times-out-under-concurrent-lead-load-even-after-the-full-gate-under-load-plan-closed.md:19 - Done when allows three returned verdicts under load, or a step bounded to host load with a named cause, with ticket ids linked
> .fgos/config.yaml:469 - the Node check names no --test-concurrency; the run sizes it from measured memory and available memory
> plans/261213-0816-stop-self-congestion/plan.md:106 - heavy test runs queue on the full-suite lock and the release gate seat waits in line
> plans/261215-2006-plan-close-brings-source-rows-to-done/reports/rows-under-done-plans.md:42 - no three consecutive runs under two live leads are recorded and no ticket ids are linked
> .fgos/runtime/head-tickets/supervisor-forgent/c-2782858-1798038196679.json:1 - release run of 2026-12-23 ended released
> .fgos/runtime/head-tickets/supervisor-forgent/c-1407795-1798061724769.json:1 - release run of 2026-12-23 ended released
> .fgos/runtime/head-tickets/supervisor-forgent/c-1927898-1797998918565.json:1 - Node check returned checks-failed with named tests, not a timeout
> packages/run-supervisor/rust/src/head_request.rs:2463 - one release step may run 90 minutes

Source: p-pe3zvyr3sk

discussion: settled
