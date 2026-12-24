---
id: ds-dhthlgvzlt
title: "Discovery: Make the root-into-main merge-gate test independent of wall-clock under load"
status: open
source:
  - p-zczlfzaymo
created: 2026-12-24
case: wf-run-1798093145749-116aa347
---

# Discovery: Make the root-into-main merge-gate test independent of wall-clock under load

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The test named by the item, test/direct/merge-gate.test.mjs, was deleted with approve after the row was opened. Land runs no verify, and no successor test was found by text search.

**Open: the missing point**

> Whether the row has any remaining work: close it as obsolete (recommended), or name a currently existing flaky test or behaviour it should be retargeted to.

**Evidence**

> plans/backlog/p-zczlfzaymo-make-the-root-into-main-merge-gate-test-independent-of-wall-clock-under-load.md:16 - the item targets test/direct/merge-gate.test.mjs:131
> .fgos/runtime/head-tickets/supervisor-forgent/c-459533-1796938425997.log:6636 - the recorded failure is 'verify never started'
> git show 4b667b497c (2026-12-16, ancestor of HEAD) - deletes test/direct/merge-gate.test.mjs, src/verbs/merge/approve.mjs and src/runner/merge.mjs
> packages/land/rust/src/land.rs:1886 - land verifies nothing, so no gate run is part of it

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> Make the root-into-main merge-gate test independent of wall-clock under load
> 
> 
> # Why
> 
> test/direct/merge-gate.test.mjs:131 (verify runs under the trunk merge slot without the main checkout mutex) fails with 'verify never started' after 21 s under load or low disk, and stops releases from main. Same flaky-timing family as done row p-3s3x2sjk7e.
> 
> # Done when
> 
> The test proves the behaviour without a wall-clock wait, and passes under load.
> 
> # Notes
> 
> Evidence: release ticket c-459533-1796938425997, log .fgos/runtime/head-tickets/supervisor-forgent/ line 6630.

**Open point**

> Whether the row has any remaining work: close it as obsolete (recommended), or name a currently existing flaky test or behaviour it should be retargeted to.

Source: p-zczlfzaymo
