---
id: ds-e5k2kqonep
title: "Discovery: Retire the Rust-host parity helpers now that verb-parity.test.mjs is gone"
status: settled
source:
  - p-vie6so2ytc
created: 2026-12-24
case: wf-run-1798155819793-0bff2d2a
---

# Discovery: Retire the Rust-host parity helpers now that verb-parity.test.mjs is gone

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> PARITY_CASES_DIR, parityBaseEntrySpec and loadParityTable are used only inside test/rust-host/harness.mjs and by their own tests in harness.test.mjs; test/rust-host/parity-cases/ does not exist. The change is confined to those two files.

## 4. Quyết định đã chốt

**D1**

> Remove the three exports, the then-unused pathToFileURL import (harness.mjs:40), harness.test.mjs:90-91 and the whole 'a parity table loads by name' test.

**D2**

> Keep the release: entry kind (parseReleaseEntry) and its tests: it is not one of the named helpers. Rewrite harness.mjs:22-32 to describe only that entry, without the parity-base recipe.

**D3**

> Fix the stale comment at harness.mjs:783-784 that says init has its parity table.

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

> ! grep -rnE 'PARITY_CASES_DIR|parityBaseEntrySpec|loadParityTable|FGOS_TEST_PARITY_BASE' test scripts packages && node scripts/run-tests.mjs test/rust-host/harness.test.mjs

**Evidence**

> test/rust-host/harness.mjs:45 - PARITY_CASES_DIR points at parity-cases/, a directory that does not exist
> test/rust-host/harness.mjs:181 - parityBaseEntrySpec; the only caller found is harness.test.mjs:90-91
> test/rust-host/harness.mjs:194 - loadParityTable; the only caller found is the 'a parity table loads by name' test in harness.test.mjs
> test/rust-host/harness.mjs:202 - the only use of pathToFileURL
> test/rust-host/release-tree.test.mjs:17 - the other importer of harness.mjs takes only generateCoverageFloorCases and runParitySuite
> test/rust-host/harness.mjs:31 - the recipe comment names parityBaseEntrySpec()

Source: p-vie6so2ytc

discussion: settled
