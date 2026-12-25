---
id: ds-bdjndv3gp4
title: "Discovery: Pure portfolio rules of supervision live in a domain-valued home, so portfolio_verdict.rs needs no exception"
status: settled
source:
  - p-qe4u6pwu7r
created: 2026-12-25
case: wf-run-1798158453907-89f1cbec
---

# Discovery: Pure portfolio rules of supervision live in a domain-valued home, so portfolio_verdict.rs needs no exception

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The goal and done condition are fixed by the row, and the one technical obstacle (a call into the infra component identity) has an in-repo remedy that needs no product choice. Planning must still obtain the owner approval that a new component row requires.

## 4. Quyết định đã chốt

**D1**

> Move portfolio.rs and portfolio_verdict.rs together: each imports the other.

**D2**

> The home is a subcomponent of supervision with hexagon: domain, as its own crate (proposed packages/supervision/rules/, name open to planning), owning the plan-vocabulary.v1 contract so it meets the rule that a subcomponent owns something by name. A directory alone would still need a component row or an exception.

**D3**

> Remove the dependency on fgos-identity before the split: move the pure valid_machine_id rule to a kernel home (still one check) or have the caller supply it; planning picks which.

**D4**

> Remove both path exceptions (portfolio.rs and portfolio_verdict.rs); queue.rs keeps its own and is out of scope because it reads the file system.

**D5**

> A new component row needs owner approval (--approved-by); ask it in the plan approval question.

## Hand-off

**Outcome (the item as written)**

> Pure portfolio rules of supervision live in a domain-valued home, so portfolio_verdict.rs needs no exception
> 
> 
> # Why
> 
> Plan 261218-0042 marked packages/supervision/rust/src/portfolio_verdict.rs hexagon domain by an exceptions line: the file is pure (builds plan facts, asks write-scope, graph and resource-referee) inside a component whose other files are use-case and infra.
> 
> # Done when
> 
> The pure portfolio files sit where the component value already says domain (a split of the supervision crate or module tree), the exceptions line is removed, and authority check --all stays at zero.
> 
> # Notes
> 
> Opened by plan 261218-0042-authority-violations-to-zero, whose exceptions lines name this row as the one that removes them.

**Verify command**

> ! grep -q p-qe4u6pwu7r packages/component-authority/model/components.yaml && fgos coding authority check --all && cargo test --workspace

**Evidence**

> packages/component-authority/model/components.yaml:501 - supervision default is hexagon: use-case
> packages/component-authority/model/components.yaml:520 - portfolio.rs is domain by a path exception
> packages/component-authority/model/components.yaml:526 - portfolio_verdict.rs is domain by the exception that names p-qe4u6pwu7r
> packages/supervision/rust/src/portfolio.rs:7 - imports portfolio_verdict
> packages/supervision/rust/src/portfolio_verdict.rs:7 - imports portfolio::Plan
> packages/supervision/rust/src/portfolio.rs:359 - calls fgos_identity::machine::valid_machine_id
> packages/component-authority/model/components.yaml:242 - identity is hexagon: infra
> packages/identity/rust/src/machine.rs:21 - valid_machine_id is a pure string check in a file that also does std::fs
> docs/platform/component-authority/spec.md:345 - the checker pins Cargo dependencies on a crate root, so a domain crate depending on identity would be judged there (inferred, not run)
> docs/platform/component-authority/spec.md:166 - a subcomponent owns something by name; a difference in layering value alone stays a path exception
> plans/261220-2125-one-value-order/plan.md:4 - another plan that touched these files is done

Source: p-qe4u6pwu7r

discussion: settled
