---
id: ds-nlcvasn6ng
title: "Discovery: The questions crate (domain) depends on the event-store crate (infra): the one remaining violation of authority check --all"
status: settled
source:
  - p-cp5ucx45gk
created: 2026-12-25
case: wf-run-1798158093200-a0fdfe0e
---

# Discovery: The questions crate (domain) depends on the event-store crate (infra): the one remaining violation of authority check --all

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Already done. The row was filed 2026-12-20; commit 003bd6112e (2026-12-21) moved the platform answer behind the questions-owned QuestionLog port and demoted fgos-event-store to a dev-dependency, which the authority checker does not count as an edge. What remains is to run the verify command and close the row through its normal door, with no code change.

## 4. Quyết định đã chốt

**D1**

> Take the port route the row names (already implemented); declare no exception.

**D2**

> Add no code or test. I found no test that runs on Linux, macOS or Windows and asserts this particular edge: the proof is the authority check itself, plus the generic reader assertion that a dev-dependency is not an edge.

## Hand-off

**Outcome (the item as written)**

> The questions crate (domain) depends on the event-store crate (infra): the one remaining violation of authority check --all
> 
> 
> # Why
> 
> fgos coding authority check --all answers 1 violation on main: packages/questions/rust/src/lib.rs (domain) depends on packages/event-store/rust/src/lib.rs (infra), rule order-downward of the hexagon layering. It was left outside plan 261219-2306, which narrowed its criterion 4 on the owner's answer A to q-wlxtbhslmg (2026-12-20).
> 
> # Done when
> 
> authority check --all answers 0 violations: the questions-to-event-store edge goes through a port the questions crate owns, or the model records a reasoned exception through the declare door; one owning test.
> 
> # Notes
> 
> Discovered while closing plan 261219-2306. Do not touch the platform-foundations retirement here (row p-iumxmviudu).

**Verify command**

> fgos coding authority check --all --json | jq -e '.data.counts.violations == 0'

**Evidence**

> packages/questions/rust/Cargo.toml:17 - fgos-event-store is listed under [dev-dependencies] only
> packages/questions/rust/src/store.rs:26 - the QuestionLog port declares platform_supported()
> packages/questions/rust/src/usecase.rs:147 - the use case asks the port, not the event-store crate
> apps/fgos/src/wiring/questions.rs:187 - the host adapter answers with fgos_event_store::lifecycle::platform_supported()
> domains/coding/rust/src/authority/check/cargo.rs:24 - only dependencies and target.*.dependencies sections become Cargo edges
> domains/coding/rust/tests/authority_check_edges.rs:224 - asserts a dev-dependency is not an edge
> plans/261219-2306-component-authority-small-fixes/reports/closing.md:20 - the violation as recorded before the fix

Source: p-cp5ucx45gk

discussion: settled
