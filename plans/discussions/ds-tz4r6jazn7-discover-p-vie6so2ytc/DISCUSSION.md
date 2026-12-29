---
id: ds-tz4r6jazn7
title: "Discovery: Retire the Rust-host parity helpers now that verb-parity.test.mjs is gone"
status: settled
source:
  - p-vie6so2ytc
created: 2026-12-24
case: wf-run-1798155655094-8782af5d
---

# Discovery: Retire the Rust-host parity helpers now that verb-parity.test.mjs is gone

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> PARITY_CASES_DIR, parityBaseEntrySpec and loadParityTable are referenced only by harness.mjs itself and harness.test.mjs, so they can be removed together with their tests and the recipe that describes them.

## 4. Quyết định đã chốt

**D1**

> Remove PARITY_CASES_DIR, parityBaseEntrySpec and loadParityTable from harness.mjs, and the pathToFileURL import that only loadParityTable uses.

**D2**

> In harness.test.mjs, delete the parity-table test and drop the two parityBaseEntrySpec assertions and three imports; keep the rest of the release-entry test, which proves release: entry behaviour.

**D3**

> Keep the release: entry kind (parseReleaseEntry and its two tests): the item does not name it, and the 2026-11-15 history entry of docs/platform/host-invocation-routing/spec.md names it. Do not edit that history entry.

**D4**

> Rewrite the header comment (harness.mjs lines 22-32) to describe only the release: entry, and drop the stale 'parity table' remark in the init comment (lines 783-784).

## Hand-off

**Outcome (the item as written)**

> Retire the Rust-host parity helpers now that verb-parity.test.mjs is gone
> 
> 
> # Why
> 
> With test/rust-host/verb-parity.test.mjs deleted (p-zbv4rdykvd), the parity exports of test/rust-host/harness.mjs (PARITY_CASES_DIR, parityBaseEntrySpec, loadParityTable, lines 30-31, 45, 180-200) have no consumer except harness.test.mjs tests of the helpers themselves, and the recipe comment describes a flow that no longer exists. Found by the independent review of commit dd8c2eb892.
> 
> # Done when
> 
> The parity helpers and the harness.test.mjs cases that test only them are removed in one change (L10), and nothing else references them.
> 
> # Notes
> 
> Out of the 6-file footprint of plan 261218-2326-fast-p-zbv4rdykvd, so not done there.

**Verify command**

> node scripts/run-tests.mjs test/rust-host/harness.test.mjs test/rust-host/release-tree.test.mjs && ! git grep -nE 'PARITY_CASES_DIR|parityBaseEntrySpec|loadParityTable|FGOS_TEST_PARITY_BASE' -- test scripts apps packages

**Evidence**

> test/rust-host/harness.mjs:45 - PARITY_CASES_DIR export; its only uses are line 194 and harness.test.mjs lines 16 and 570
> test/rust-host/harness.mjs:181 - parityBaseEntrySpec export; its only callers are harness.test.mjs lines 90-91
> test/rust-host/harness.mjs:194 - loadParityTable export; its only callers are harness.test.mjs lines 561-566
> test/rust-host/harness.mjs:40 - pathToFileURL is used only at line 202, inside loadParityTable
> test/rust-host/harness.test.mjs:553 - the parity-table test covers only loadParityTable and PARITY_CASES_DIR
> test/rust-host/release-tree.test.mjs:20 - the other harness.mjs importer takes only generateCoverageFloorCases and runParitySuite
> test/rust-host - the directory listing has no verb-parity.test.mjs and no parity-cases/
> docs/platform/host-invocation-routing/spec.md:121 - per-step parity runners and tables are deleted by the change that closes the step; the text names the release: entry

Source: p-vie6so2ytc

discussion: settled
