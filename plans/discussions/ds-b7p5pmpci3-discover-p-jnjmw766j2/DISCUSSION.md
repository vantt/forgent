---
id: ds-b7p5pmpci3
title: "Discovery: Live check: gate cargo run builds with line tables only on the installed release"
status: settled
source:
  - p-jnjmw766j2
created: 2026-12-24
case: wf-run-1798104812711-1d0fc34e
---

# Discovery: Live check: gate cargo run builds with line tables only on the installed release

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Run one fgos coding test run with a full Rust workspace on this machine, compare the test executables with the pre-change baseline, and record the result under p-jnjmw766j2 in measure-protocol.md. The setting now comes from the root Cargo.toml dev profile, not from the gate's cargo child, so the item's title and Why section describe a removed mechanism; the outcome to check is unchanged.

## 4. Quyết định đã chốt

**D1**

> Check the effect (test executable size, no new red), not CARGO_PROFILE_DEV_DEBUG: that env was removed and the owning test now asserts no child sets a CARGO_PROFILE_ variable.

**D2**

> Baseline is measure-protocol.md section 6 arm A: 186 test executables, 15.1 GB; arm D was 7.7 GB. Record count and total size, and compare mean size per executable if the count has changed.

**D3**

> Attribute any red against the branch point, so trunk's existing red does not count as new red.

## Hand-off

**Outcome (the item as written)**

> Live check: gate cargo run builds with line tables only on the installed release
> 
> 
> # Why
> 
> Plan 261218-2353 phase 4 set CARGO_PROFILE_DEV_DEBUG=line-tables-only on the gate's cargo child (ddf03a9763). The installed fgos still runs trunk's older run.rs, so no gate run has used the setting yet; the saving (CPU -36%, bytes written -56% in the measurement) is proven only by a unit test and a bench.
> 
> # Done when
> 
> After the next installed release, one fgos coding test run on this machine shows test executables about half the size of before and no new red, recorded in the plan's measure-protocol.md.
> 
> # Notes
> 
> Criterion 10 of phase 4, live-proof. Source: plans/261218-2353-rust-test-run-faster/reports/implement-261219-1345-phase-04-closing.md.

**Verify command**

> grep -n 'p-jnjmw766j2' plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md

**Evidence**

> Cargo.toml:73-74 - [profile.dev] debug = "line-tables-only"; the comment at lines 68-72 says this is the one place the dev debug level is set
> domains/coding/rust/tests/test_run.rs:352-367 - asserts no child sets CARGO_PROFILE_* and the root manifest keeps line tables only
> CHANGELOG.md:156 - fgos coding test run no longer sets CARGO_PROFILE_DEV_DEBUG on its cargo child
> plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md:215 - arm A test executables: 186, 15.1 GB
> plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md:218 - arm D test executables: 7.7 GB
> plans/261218-2353-rust-test-run-faster/reports/measure-protocol.md:255-304 - the last section is 7; no live-check record for this row exists

Source: p-jnjmw766j2

discussion: settled
