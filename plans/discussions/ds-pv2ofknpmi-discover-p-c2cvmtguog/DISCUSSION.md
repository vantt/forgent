---
id: ds-pv2ofknpmi
title: "Discovery: A fresh land candidate rebuilds all 40 workspace crates in a warm pool slot, so the pool saves 28% and not 40%"
status: open
source:
  - p-c2cvmtguog
created: 2026-12-24
case: wf-run-1798076922164-55869a6f
---

# Discovery: A fresh land candidate rebuilds all 40 workspace crates in a warm pool slot, so the pool saves 28% and not 40%

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The item's subject no longer exists: land runs no gates or build, and the warm target pool was removed. Release checks still build a fresh checkout into a warm fixed target, so a related cost may remain, but the item does not ask for that and it has not been measured there.

**Open: the missing point**

> Should p-c2cvmtguog be closed as obsolete (pool retired), or retargeted to the release check's fresh checkout build in .fgos/runtime/release/cargo-target? If retargeted, is the target still at most 60% warm against cold (or is 72% accepted), measured with which command, and how does the guarantee that the target never holds output newer than its sources apply to a single target with no pool slot?

**Evidence**

> docs/platform/land/spec.md:164-169 - 2026-12-16: land became a trunk transaction only; gates, regenerate and the gate target pool left the door
> docs/platform/git/spec.md:1194 - 2026-12-16: the gate candidate family and the land-target lock were deleted; pool/<k> directories are leftovers that the targets reap cleans
> packages/run-supervisor/rust/src/head_request.rs:2689-2690 - release checks run in a checkout with CARGO_TARGET_DIR at .fgos/runtime/release/cargo-target, one fixed target used only by release checks
> packages/run-supervisor/rust/src/head_request_names.rs:11 - RELEASE_CARGO_TARGET is .fgos/runtime/release/cargo-target
> plans/261213-0816-land-and-run-fail-early-visible/reports/target-pool-measure.md:1-22 - the 72% figure was measured for the pool: 249 crates cold, 40 workspace crates warm, because the fresh checkout's sources are newer than the outputs
> plans/261213-0816-land-and-run-fail-early-visible/plan.md:151-153 - criterion 15 is debt-ok and defined on a candidate checkout built into a warm pool slot

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> A fresh land candidate rebuilds all 40 workspace crates in a warm pool slot, so the pool saves 28% and not 40%
> 
> 
> # Why
> 
> Criterion 15 (debt-ok) of plan 261213-0816-land-and-run-fail-early-visible was measured on 2026-12-16: median 39 s warm against 54 s cold, 72% where 60% was the target. Every source of a fresh checkout is newer than the slot's outputs, so cargo reuses only the dependencies.
> 
> # Done when
> 
> The same measure (reports/target-pool-measure.md there) shows at most 60%, or the owner accepts 72% as enough.
> 
> # Notes
> 
> The fresh checkout is also what keeps a slot from holding output newer than its sources; a faster way must keep that guarantee.

**Open point**

> Should p-c2cvmtguog be closed as obsolete (pool retired), or retargeted to the release check's fresh checkout build in .fgos/runtime/release/cargo-target? If retargeted, is the target still at most 60% warm against cold (or is 72% accepted), measured with which command, and how does the guarantee that the target never holds output newer than its sources apply to a single target with no pool slot?

Source: p-c2cvmtguog
