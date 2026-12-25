---
id: ds-xwegv37skl
title: "Discovery: Finish the leftovers of macOS node-suite plan phase 5 (gap row, census, closing report, macOS CI)"
status: settled
source:
  - p-6qbzyyvf2m
created: 2026-12-25
case: wf-run-1798168289390-32debb90
---

# Discovery: Finish the leftovers of macOS node-suite plan phase 5 (gap row, census, closing report, macOS CI)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> What is left: delete the stale event-store and lock-driver entries from MACOS_GAPS and fix their helper test, confirm on macOS CI that the lifted tests pass, and write closing.md, macos-leg-after.md and the final integration evidence of plan 261217-2011. The census is already fresh, criterion 2 is already read, and criterion 7 has CI runs on record that still have to be written into the plan's report.

## 4. Quyết định đã chốt

**D1**

> Do not point the event-store gap at p-zsy3fmbcpd, which is now done. Delete the event-store entry: the plan says a landed row lifts its tests by deleting one line. Keep the name in KNOWN_MACOS_GAPS.

**D2**

> Delete the lock-driver entry too (p-ciwn2xwl4i is done); it is the same defect in the same table. The confinement entry stays (p-gl243nld2h is still proposed).

**D3**

> A test that still fails on macOS once lifted is fixed, or tagged with a gap that names an open row. macOS is a required CI leg, so read the macOS job on a pushed branch before landing.

**D4**

> The census needs no regeneration: d4f6a66f74 removed the tracked file and the census is now computed when checked. A scan of this checkout reports 0 undeclared sites.

**D5**

> Criterion 2 is met and recorded: run 50250606594 on 2ade4b3866. For criterion 7, record the main-branch macOS runs already read by plan 261220-1049 (50569004876; 50599606668) in macos-leg-after.md; that also answers proposed row p-xvqtjidt3w, which asks for the same report.

**D6**

> Closing the old workflow case (question q-dxlzk4yvbk) is outside the item's four done conditions.

## Hand-off

**Outcome (the item as written)**

> Finish the leftovers of macOS node-suite plan phase 5 (gap row, census, closing report, macOS CI)
> 
> 
> # Why
> 
> Plan 261217-2011-macos-node-suite-portable is recorded done and its phases 1-4 reached main through sync merge ad6fed14d1, not through a land, so its phase 5 never ran. Its lead listed four leftovers (help event 2367c4e3609b4702).
> 
> # Done when
> 
> (1) the event-store gap in test/helpers/macos-gaps.mjs names open row p-zsy3fmbcpd instead of done row p-udfc3pk6f2; (2) the git-one-door census is proven fresh after merge ad6fed14d1; (3) the plan's reports/closing.md and integration evidence are written; (4) acceptance criteria 2 and 7 of that plan are read on macOS CI.
> 
> # Notes
> 
> The lead's sandbox could not run git-one-door-scan (EROFS on .fgos/runtime/git-addon). Its open workflow case wf-run-1797700232283-71e10ea7 still needs closing from an unconfined session; owner question q-dxlzk4yvbk covers that.

**Verify command**

> node scripts/run-tests.mjs test/helpers/macos-gaps.test.mjs test/setup/git-mutation-census.test.mjs test/git/one-door.test.mjs && ! grep -qE 'p-udfc3pk6f2|p-ciwn2xwl4i' test/helpers/macos-gaps.mjs && test -s plans/261217-2011-macos-node-suite-portable/reports/closing.md && test -s plans/261217-2011-macos-node-suite-portable/reports/macos-leg-after.md && test -s plans/261217-2011-macos-node-suite-portable/reports/integration.md

**Evidence**

> test/helpers/macos-gaps.mjs:17 - event-store entry still names p-udfc3pk6f2
> test/helpers/macos-gaps.mjs:22 - lock-driver entry names p-ciwn2xwl4i
> plans/backlog.md:997 - p-zsy3fmbcpd is done
> plans/backlog.md:1691 - p-ciwn2xwl4i is done
> plans/261219-0244-macos-event-store-writes/reports/closing.md - the Event Store records on macOS; lifted tests ran green there
> test/helpers/macos-gaps.test.mjs:20 - cases at lines 20-24 and 49 assert the entries that would be deleted
> plans/261217-2011-macos-node-suite-portable/plan.md - Outcome: when a row lands, deleting one line of the table brings its tests back
> plans/261217-2011-macos-node-suite-portable/reports/lead-261218-1742-phase-5-land-refresh-blocked.md - criterion 2 met, run 50250606594
> plans/261220-1049-macos-ci-green/reports/phase-04.md - run 50599606668 on main: macOS npm test 1401 pass, 1 fail (decision-citation drift test, also red on Linux)
> d4f6a66f74 - tracked mutation-census.v1.json removed; node scripts/git-one-door-scan.mjs --root . answered 0 undeclared sites
> plans/261217-2011-macos-node-suite-portable/reports - holds no closing.md and no macos-leg-after.md
> .github/workflows/ci.yml:430 - the macOS leg runs npm test

Source: p-6qbzyyvf2m

discussion: settled
