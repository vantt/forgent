---
id: ds-nnwqwxxde6
title: "Discovery: convention-conformance test is red: 121 post-cutoff naming violations"
status: settled
source:
  - p-zay2fvvqi4
created: 2026-12-24
case: wf-run-1798096975770-fc2c4e57
---

# Discovery: convention-conformance test is red: 121 post-cutoff naming violations

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's done condition is already met. Commit e915c82402 (2026-12-14) corrected the rule for the legacy STR* and p-<8 hex> names in plans/backlog-archive and records the reason in its subject. A 2026-12-15 note then counted 4 post-cutoff names left; later logs show the test passing. Remaining work is only to close the row with this evidence.

## 4. Quyết định đã chốt

**D1**

> Do not rename the backlog-archive files: the rule accepts them through the legacy-backlog-name compatibility.

**D2**

> Make no further change to the cutoff or the rules; close the row on the existing fix, through a thin plan as the work-item door requires.

## Hand-off

**Outcome (the item as written)**

> convention-conformance test is red: 121 post-cutoff naming violations
> 
> 
> # Why
> 
> Trunk red reported 2026-12-14 by plan 261213-0816-stop-self-congestion: test/scripts/convention-conformance.test.mjs 'this repository has no blocking convention violation and no post-cutoff naming violation' fails (119 pre-cutoff, 121 post-cutoff; examples under plans/backlog-archive/STR*). Seen in gates c-1902-1797221629393 and c-11032-1797225387160; every node closing gate shows it as trunk red.
> 
> # Done when
> 
> The convention-conformance test passes on main, by renaming the violating paths or by correcting the cutoff rule, with the reason recorded.
> 
> # Notes
> 
> Not caused by stop-self-congestion; no plan owns it yet.

**Verify command**

> node scripts/run-tests.mjs test/scripts/convention-conformance.test.mjs

**Evidence**

> packages/convention/contracts/convention.rules.v1.json:219 - the backlog-item rule carries the legacy-backlog-name compatibility over plans/backlog/ and plans/backlog-archive/
> packages/convention/rust/src/operations.rs:667 - match_legacy_backlog_name accepts STR<n>-slug and p-<8 hex>-slug; added by e915c82402, an ancestor of HEAD 403bdd208e
> plans/backlog/p-4k7nx6y7yu-trunk-red-20-node-tests-fail-in-the-release-check-on-main-fgctl-init-upgrade-repair-dev-door-crash-idempotency-e2e-stage-decompose-e2e.md:29 - on 2026-12-15 the test still failed with 4 post-cutoff names, down from 121
> .fgos/runtime/head-tickets/supervisor-forgent/c-1407795-1798061724769.log:3657 - 'ok 530 - this repository has no blocking convention violation and no post-cutoff naming violation'; the ticket json beside it says release run, outcome released
> .fgos/runtime/head-tickets/lead-forgent-261224-0529-one-un-ca1a4/c-246241-1798089039434.log:3264 - the same test reports ok in a later check
> test/scripts/convention-conformance.test.mjs:200 - running it in this sandbox failed with git-addon-unavailable while inspecting a cutoff, an environment limit and not a naming count

Source: p-zay2fvvqi4

discussion: settled
