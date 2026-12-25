---
id: ds-3gfox4al6l
title: "Discovery: Trunk red: three doc-invariant Node tests fail the release check on main at d912aa7972 (verification-discipline anchor quote, retired ADR narratives, 'Lịch sử quyết định retired' heading)"
status: settled
source:
  - p-fx4b5judsa
created: 2026-12-24
case: wf-run-1798104800129-279db205
---

# Discovery: Trunk red: three doc-invariant Node tests fail the release check on main at d912aa7972 (verification-discipline anchor quote, retired ADR narratives, 'Lịch sử quyết định retired' heading)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> p-fx4b5judsa is already fixed on main: the three named tests pass (10 of 10 in the two files at HEAD fde0922a0d), so no code or doc change is left to make and the row only needs closing through its plan door.

## 4. Quyết định đã chốt

**D1**

> No new change is needed: the three failures are repaired on main, with 3de9789e94 (2026-12-20) updating the two tests.

**D2**

> The condition 'a release run no longer reports them' is supported by v0.2.0-rc.53 containing the fix, not by an inspected release-check log.

## Hand-off

**Outcome (the item as written)**

> Trunk red: three doc-invariant Node tests fail the release check on main at d912aa7972 (verification-discipline anchor quote, retired ADR narratives, 'Lịch sử quyết định retired' heading)
> 
> 
> # Why
> 
> Release ticket c-258421-1797713352413 (2026-12-20 03:56 Asia/Saigon) ended checks-failed on `fgos coding test run --only node`, so no release can ship until these pass. Failing tests: (1) domains/coding/instructions/coding-verification-discipline.md holds the anchor phrase "check while editing, test once when done" once, and every surface of the citing skill quotes it; (2) every one of the 34 retired ADR ids has its narrative present in a docs/platform area narrative or docs/platform/architecture-map.md decision-history section; (3) each target spec file carries the "Lịch sử quyết định retired" section heading exactly once. Log: .fgos/runtime/head-tickets/supervisor-forgent/c-258421-1797713352413.log.
> 
> # Done when
> 
> The three tests pass on main and a release run no longer reports them.
> 
> # Notes
> 
> Raised by the supervisor as coordination-help 73293933afca4644. Find the commit that broke each invariant (likely a recent docs or skill change) before fixing.

**Verify command**

> node --test test/docs/agents-doctrine-anchors.test.mjs test/docs/decisions-corpus-retired.test.mjs

**Evidence**

> test/docs/agents-doctrine-anchors.test.mjs:47 - the cargo commands are now required in coding-rust-compile-loop.md, which repairs failure 1 (3de9789e94)
> test/docs/decisions-corpus-retired.test.mjs:48 - the narrative target is now system-architecture/history/architecture-map-carriage.md, which repairs failures 2 and 3 (3de9789e94)
> docs/platform/system-architecture/history/architecture-map-carriage.md:589 - holds the retired-section heading; D-ADR0010, 0015 and 0017 are at lines 594, 640 and 692
> commits 84d1fa6c14 (language words removed from the verification-discipline ladder) and 4d2908e919 (architecture-map.md reduced) are the likely causes of the breaks, inferred from subjects, files and timing
> tag v0.2.0-rc.53 (2026-12-24) contains 3de9789e94 and 84d1fa6c14

Source: p-fx4b5judsa

discussion: settled
