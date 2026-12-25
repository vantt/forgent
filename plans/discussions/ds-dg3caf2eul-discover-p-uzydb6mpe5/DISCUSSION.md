---
id: ds-dg3caf2eul
title: "Discovery: Lock registry names the full-suite build seats, and the release stage cargo build takes a bounded job count"
status: settled
source:
  - p-uzydb6mpe5
created: 2026-12-24
case: wf-run-1798114576806-48675ea8
---

# Discovery: Lock registry names the full-suite build seats, and the release stage cargo build takes a bounded job count

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Both changes are small and already located. The lock row keeps its v3Path and gains the seat names in its note. The release recipe gets the job bound the test runs already use on this machine (24 cores / 3 slots = 8).

## 4. Quyết định đã chốt

**D1**

> Name the seat files as full-suite-<k>.lock (k = 1 and 2, beside full-suite.lock) in the note of the full-suite row. Do not add a schema field or new rows: the schema forbids unknown properties, v3Path is what lock_path resolves, and the phase 8 follow-up asks for the note.

**D2**

> Bound both stage commands in .fgos/config.yaml with the words env CARGO_BUILD_JOBS=8. The first stage command is cargo build --release --workspace, and scripts/build-rust-distribution.mjs runs cargo build --release --locked --workspace again with its own environment.

**D3**

> 8 is a literal for this repository's 24-core machine. No new config key: the item leaves that to the owner.

**D4**

> The 8-job measurement was taken on the dev-profile test build, not on a release build. The release-profile wall time under the bound is unmeasured, so the implementer should not claim it is unchanged.

## Hand-off

**Outcome (the item as written)**

> Lock registry names the full-suite build seats, and the release stage cargo build takes a bounded job count
> 
> 
> # Why
> 
> Phase 8 of plan 261218-2353 added two seat lock files (full-suite-1.lock, full-suite-2.lock) next to the full-suite lock, but the full-suite row in packages/holder-lock/contracts/lock-registry.v1.json does not name them, so the registry is no longer the one source for that lock. The release stage cargo build --release --workspace still runs with all cores inside the gate seat; bounding it is a change to the shared release recipe.
> 
> # Done when
> 
> The lock-registry full-suite row names the seat files and its check passes; the release stage cargo build runs with a bounded job count through the release recipe, or the row records the measured reason not to.
> 
> # Notes
> 
> Follow-ups from the phase 8 closing report. The seat count (3) and job divisor are constants in run.rs; a config key is a separate idea for the owner.

**Verify command**

> node scripts/run-tests.mjs test/holder-lock/registry-contract.test.mjs && grep -q 'full-suite-<k>\.lock' packages/holder-lock/contracts/lock-registry.v1.json && test "$(grep -c 'CARGO_BUILD_JOBS=8' .fgos/config.yaml)" -ge 2

**Evidence**

> packages/holder-lock/contracts/lock-registry.v1.json:64-72 - the full-suite row has v3Path <lockRoot>/full-suite.lock and its note names only the Node source
> packages/holder-lock/contracts/lock-registry.schema.v1.json:41 - a lock row allows no additional properties
> domains/coding/rust/src/test/run.rs:39 - CARGO_SLOTS is 3
> domains/coding/rust/src/test/run.rs:89-91 - cargo_build_jobs is available cores divided by CARGO_SLOTS, at least 1
> domains/coding/rust/src/test/run.rs:460 - build seats are full-suite-<k>.lock beside the queue lock
> .fgos/config.yaml:523-529 - release.stage runs cargo build --release --workspace, then node scripts/build-rust-distribution.mjs, with no job bound
> scripts/build-rust-distribution.mjs:44-49,145,347 - the CLI entry compiles again with the process environment
> plans/261218-2353-rust-test-run-faster/reports/implement-261219-1605-phase-08-closing.md:89-93 - the two follow-ups this item carries
> plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md:266-297 - on the test build, 8 jobs matched 24 alone and were faster under contention
> test/holder-lock/registry-contract.test.mjs:79-81 - the registry is validated against its schema

Source: p-uzydb6mpe5

discussion: settled
