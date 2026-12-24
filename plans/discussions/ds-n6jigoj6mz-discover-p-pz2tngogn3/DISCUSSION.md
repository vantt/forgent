---
id: ds-n6jigoj6mz
title: "Discovery: Live proof on the activated release: opt-in compile cache and --no-fail-fast"
status: settled
source:
  - p-pz2tngogn3
created: 2026-12-24
case: wf-run-1798105332692-df3a6706
---

# Discovery: Live proof on the activated release: opt-in compile cache and --no-fail-fast

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Done-when asks for three observations recorded in measure-protocol.md, and each maps to a field of the `fgos coding test run` run line. rc.53 is activated, and run lines written after activation already carry cargoCompileCache (null with the cache off) and cargoFailedTargets (4 and 6 targets on red runs). The open work is one run with the cache on, then writing the three records. No product code changes.

## 4. Quyết định đã chốt

**D1**

> The evidence run is on the currently activated rc.53; no new release is needed.

**D2**

> 'Cache off shows today's env' is read as cargoCompileCache null on the run line, with the cargo child getting CARGO_BUILD_JOBS and no sccache variables.

**D3**

> The red-run evidence may come from a natural red trunk run; its cargoFailedTargets should be checked against cargo's own failed-target list in that run's output.

**D4**

> The cache-on run needs sccache 0.21.0 or later on PATH. It can use a scratch home whose global config sets verify.compileCache: sccache, as phase 7's live check did, so the machine's real global config need not change.

## Hand-off

**Outcome (the item as written)**

> Live proof on the activated release: opt-in compile cache and --no-fail-fast
> 
> 
> # Why
> 
> Plan 261218-2353 landed verify.compileCache (phase 7), --no-fail-fast with cargoFailedTargets (phase 2) and build seats (phase 8) in run.rs. The installed fgos still runs an older run.rs, so none has run from an activated release.
> 
> # Done when
> 
> On the next activated rc, one fgos coding test run with verify.compileCache=sccache shows cargoCompileCache on the run line, one with it off shows today's env, and a red run lists every red cargo target, recorded in the plan's measure-protocol.md.
> 
> # Notes
> 
> Live-proof follow-up of plan 261218-2353; owner: lead of the next rc. Related: p-jnjmw766j2 (line tables live check).

**Verify command**

> grep -n 'p-pz2tngogn3' plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md && grep -n 'cargoCompileCache' plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md && grep -n 'cargoFailedTargets' plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md

**Evidence**

> plans/backlog/p-pz2tngogn3-live-proof-on-the-activated-release-opt-in-compile-cache-and-no-fail-fast.md:20 - Done when names the three observations and the record file
> domains/coding/rust/src/test/run.rs:930 - the run line writes cargoCompileCache (sccache version or null)
> domains/coding/rust/src/test/run.rs:933 - the run line writes cargoFailedTargets
> domains/coding/rust/src/test/run.rs:141 - the cache is on only when verify.compileCache is sccache; otherwise no cache env
> domains/coding/rust/src/test/cargo.rs:384 - the cargo child starts with test --no-fail-fast
> .fgos/installation/activation.json - releaseVersion v0.2.0-rc.53, activatedAt 2026-12-24T06:50:43Z
> .fgos/runtime/test-affected-runs.jsonl - lines at 2026-12-24T07:59:34Z and 09:27:57Z have cargoStatus 101, cargoCompileCache null, and 4 and 6 cargoFailedTargets
> plans/261218-2353-rust-test-run-faster/reports/implement-261219-1643-phase-07-closing.md:41 - the cache-on live check used a branch-built binary and a scratch home, so it is not release proof

Source: p-pz2tngogn3

discussion: settled
