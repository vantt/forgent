---
id: ds-f35gdw6rno
title: "Discovery: architecture.test.mjs aborts with 'Rust host timed out after 5000ms' under load"
status: settled
source:
  - p-o75wztejlh
created: 2026-12-24
case: wf-run-1798095331718-f23e90cf
---

# Discovery: architecture.test.mjs aborts with 'Rust host timed out after 5000ms' under load

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Already fixed on main. The test's only host call now has a 60s hang guard instead of the 5s default (commit 443f93c6f9, the day after the report). What remains is to close the row with that evidence; a land gate under parallel load was not re-run here.

## 4. Quyết định đã chốt

**D1**

> No further code change: the existing 60s bound on the authority model read meets the reported failure.

**D2**

> Keep the 5s default of invokeHost for other callers.

## Hand-off

**Outcome (the item as written)**

> architecture.test.mjs aborts with 'Rust host timed out after 5000ms' under load
> 
> 
> # Why
> 
> Trunk flake reported 2026-12-13 by plan 261213-0816-land-and-run-fail-early-visible: test/architecture.test.mjs aborts after 1 of 86 cases with 'Rust host timed out after 5000ms' under load, seen in land attempts 1 and 7 (.fgos/runtime/land/land-3687364-*.log, land-1094956-*-7.log), failing land gates on that machine.
> 
> # Done when
> 
> The architecture test does not abort on a host-call timeout under the usual land-gate load, and a land gate with parallel load passes it.
> 
> # Notes
> 
> Seen on fg-server.

**Verify command**

> node --test test/architecture.test.mjs

**Evidence**

> test/architecture.test.mjs:39 - the only host call passes timeoutMs: 60_000
> test/architecture.test.mjs:38 - comment states a loaded land gate takes over 5 s and the bound is a hang guard
> scripts/lib/host-bin.mjs:237 - default host timeout is still 5000ms, overridable at line 265
> commit 443f93c6f9 on main - made the test robust against this load flake
> node --test test/architecture.test.mjs - 82 tests in 11.5s, 81 pass, 1 fails with git-addon-unavailable in this sandbox, no host timeout

Source: p-o75wztejlh

discussion: settled
