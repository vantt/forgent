---
id: ds-qnt7rvblaq
title: "Discovery: fgos coding verify stops cargo at the first failing crate"
status: settled
source:
  - p-aid6tyusln
created: 2026-12-24
case: wf-run-1798100834283-ca1e16fb
---

# Discovery: fgos coding verify stops cargo at the first failing crate

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Already delivered on main by plan 261218-2353 (status done): the cargo child is `cargo test --no-fail-fast`, failed targets go to cargoFailedTargets, and verify's `tests` check is `fgos coding test run`, so it inherits this. The row needs closing through a thin plan citing that evidence, not new code. Live proof on an activated release is tracked separately by p-pz2tngogn3.

## 4. Quyết định đã chốt

**D1**

> 'Reports each crate's result' is read as met by cargo's own per-binary output plus the failed-target list in cargoFailedTargets; no new per-crate summary table is added (RUL104).

**D2**

> verify still stops at the first failing check. That is between checks, not between crates, and is outside this item; `tests` is the last check in this repo's verify.checks.

**D3**

> A crate that fails to compile can still stop cargo before all tests run: --no-fail-fast covers test failures. The observed incident was a test failure, so compile errors are outside this item.

## Hand-off

**Outcome (the item as written)**

> fgos coding verify stops cargo at the first failing crate
> 
> 
> # Why
> 
> In plan 261218-1217 the verify tests check stopped at fgos --bin after one flaky failure, so the other reached crates never ran; the lead had to rerun 28 crates by hand with --no-fail-fast.
> 
> # Done when
> 
> fgos coding test run (and verify's tests check) runs every reached crate even when one fails, and reports each crate's result.
> 
> # Notes
> 
> Source: plans/261218-1217-iron-law-refusal-from-facts/reports/lead-261218-1705-closing-report.md follow-up 4. The addon digest race half is covered by p-v3lldourz3 / plan 261218-1525.

**Verify command**

> cargo test -p fgos-coding --test all test_run::a_red_cargo_run_runs_every_binary_and_its_run_line_names_every_failed_target

**Evidence**

> domains/coding/rust/src/test/cargo.rs:380-392 - the cargo child is spawned as `cargo test --no-fail-fast <args>`
> domains/coding/rust/src/test/run.rs:431-445 - failed_cargo_targets collects every `to rerun pass` target from cargo's stderr
> domains/coding/rust/src/test/run.rs:855-933 - cargo runs even after a red Node side, and the run line carries cargoStatus and cargoFailedTargets
> domains/coding/rust/tests/test_run.rs:627-686 - owning proof: the argv has --no-fail-fast and two failed targets are both recorded
> domains/coding/rust/src/verify.rs:133-160 - verify breaks at the first failing check
> .fgos/config.yaml:400-407 - the `tests` verify check runs `fgos coding test run --base {base}`
> CHANGELOG.md:179 - the --no-fail-fast behaviour is recorded as a shipped change
> plans/261218-2353-rust-test-run-faster/plan.md:59 - core criterion 3 requires every selected test binary to run and every failed one to be named
> plans/261218-1217-iron-law-refusal-from-facts/reports/lead-261218-1705-closing-report.md:128-130 - the follow-up this row came from

Source: p-aid6tyusln

discussion: settled
