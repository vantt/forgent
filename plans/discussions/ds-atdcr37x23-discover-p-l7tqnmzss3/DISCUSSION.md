---
id: ds-atdcr37x23
title: "Discovery: workflow propose refuses any writing slice in a crate with more than 30 tests (test-scan-too-wide), however small the slice"
status: settled
source:
  - p-l7tqnmzss3
created: 2026-12-24
case: wf-run-1798135956654-66647019
---

# Discovery: workflow propose refuses any writing slice in a crate with more than 30 tests (test-scan-too-wide), however small the slice

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Already delivered in source. A slice whose crate has more than 30 tests is no longer refused: validate_proposal reports a wide expansion (count, trees, terms) with ok true. test-scan-too-wide now fires only above 40 search terms. The row is still 'proposed', so what remains is verifying and closing it, not implementing.

## 4. Quyết định đã chốt

**D1**

> No new implementation: the refusal described in the item was removed by b4ccce0567 (2026-12-19).

**D2**

> The later commits fd5d073f1e and 98c848ef84 keep the tests of a wide scan out of the write scope, overlap check and commands: they are run, not written (core/skills/fgos-cook/references/propose.md). This is how 'carried as verify scope' now reads.

## Hand-off

**Outcome (the item as written)**

> workflow propose refuses any writing slice in a crate with more than 30 tests (test-scan-too-wide), however small the slice
> 
> 
> # Why
> 
> A lead cannot open a writing case for a one-file change in fgos-questions or fgos-event-store: propose maps a changed .rs file to its whole crate (dir and name as search terms), finds 61 tests and refuses test-scan-too-wide (limit TEST_SCAN_TESTS = 30, packages/workflow/rust/src/propose/validate.rs). Cutting the slice cannot help, since the unit of the scan is the crate. Seen 2026-12-19 on plan 261219-0244-macos-event-store-writes phase 1; the relay bug p-a3pwwllx27 also hides the refusal from the lead (it reads as host-output-unreadable).
> 
> # Done when
> 
> A one-file writing slice in a crate with many tests proposes ok, with the crate's tests carried as its verify scope instead of a refusal; a test in packages/workflow/rust proves it.
> 
> # Notes
> 
> Read with the release binary outside the head socket: refusals [{code: test-scan-too-wide, detail: 61 tests exercise the code this slice changes (limit 30)}]. Docs, workflow yml and node-addon slices of the same plan propose ok.

**Verify command**

> cargo test -p fgos-workflow --test propose a_scan_of_more_than_thirty_tests

**Evidence**

> packages/workflow/rust/src/propose/validate.rs:448 - more than TEST_ADD_MAX (30) tests pushes a wide expansion, not a refusal
> packages/workflow/rust/src/propose/validate.rs:416 - test-scan-too-wide is raised only when search terms exceed TEST_SCAN_TERMS (40)
> packages/workflow/rust/tests/propose.rs:609 - test proves 31 tests give no refusals and a wide expansion
> core/skills/fgos-cook/references/propose.md:81 - documents that a slice with many tests is not refused
> CHANGELOG.md:180 - records the fix for this refusal
> plans/backlog.md:137 - row p-l7tqnmzss3 is still proposed

Source: p-l7tqnmzss3

discussion: settled
