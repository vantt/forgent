---
id: ds-z7yq5zah4g
title: "Discovery: Measure the opt-in sccache cache with incremental kept for workspace crates"
status: settled
source:
  - p-5bfotvajc3
created: 2026-12-24
case: wf-run-1798082419973-ddcf6135
---

# Discovery: Measure the opt-in sccache cache with incremental kept for workspace crates

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Measure two cached arms, (A) today's env with CARGO_INCREMENTAL=0 and (B) the same env with CARGO_INCREMENTAL unset, on phase 7's two scenarios (fresh build folder with a warm cache from another path; warm folder after a one-line edit in fgos-process). Then run.rs keeps the cheaper arm and measure-protocol.md records the numbers.

## 4. Quyết định đã chốt

**D1**

> Cost is the median CPU-s of the cargo tree plus the sccache server tree, the figure the item and phase 7 quote; wall time and written GB are recorded beside it.

**D2**

> Arm B leaves CARGO_INCREMENTAL unset rather than setting it to 1, which is the gate default the protocol names.

**D3**

> An arm that is no dearer in both scenarios wins. If they split, compare the sum of one fresh-folder build and one edit-loop build (equal weight, chosen in this verdict because no weighting is recorded) and state the split in measure-protocol.md.

**D4**

> The no-cache arm is re-measured in the same session as a reference; numbers from another day are not compared directly (measure-protocol.md section 3, point 4).

**D5**

> The cache stays opt-in and off by default; this item only chooses the env it passes.

## Hand-off

**Outcome (the item as written)**

> Measure the opt-in sccache cache with incremental kept for workspace crates
> 
> 
> # Why
> 
> Plan 261218-2353 phase 7 (cf3fbf4fda) adopted verify.compileCache=sccache with CARGO_INCREMENTAL=0. It cut a fresh-folder workspace build by 45% CPU-s but made the edit loop cost 77% more CPU-s, because incremental is off. Dependencies never compile incrementally, so caching only them while workspace crates keep incremental may keep most of the fresh-path saving without the edit-loop cost.
> 
> # Done when
> 
> Both arms (incremental off for all, incremental kept for workspace crates) are measured by the plan's measure protocol and run.rs adopts the cheaper one, recorded in measure-protocol.md.
> 
> # Notes
> 
> Source: plans/261218-2353-rust-test-run-faster/reports/implement-261219-1643-phase-07-closing.md.

**Verify command**

> grep -qi sccache plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md && cargo test -p fgos-coding --no-fail-fast

**Evidence**

> domains/coding/rust/src/test/run.rs:248-249 - the cache env sets CARGO_INCREMENTAL=0 because incremental makes workspace units uncacheable
> domains/coding/rust/tests/test_run.rs:1003 - the compile-cache test asserts CARGO_INCREMENTAL is 0
> plans/261218-2353-rust-test-run-faster/phase-07-content-addressed-cache.md:375-402 - fresh folder 519.6 to 285.6 CPU-s (-45%); edit loop 162.6 to 287.1 CPU-s (+77%)
> plans/261218-2353-rust-test-run-faster/phase-07-content-addressed-cache.md:410 - the cache with incremental kept was not measured
> plans/261218-2353-rust-test-run-faster/phase-07-content-addressed-cache.md:444 - in the spike, a cold sccache build with default incremental ran and reported incremental units as blocked
> plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md:17-35 - environment, warm-up, dirtying, load rule, three repeats and median
> docs/how-to/use-fast-test-feedback-commands.md:113-116 - the how-to says the cargo child builds with CARGO_INCREMENTAL=0

Source: p-5bfotvajc3

discussion: settled
