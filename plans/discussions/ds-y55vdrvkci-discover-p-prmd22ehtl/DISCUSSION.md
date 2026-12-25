---
id: ds-y55vdrvkci
title: "Discovery: authority check cannot see contract consumption by exec, request, event or document"
status: open
source:
  - p-prmd22ehtl
created: 2026-12-25
case: wf-run-1798157593735-ed951fef
---

# Discovery: authority check cannot see contract consumption by exec, request, event or document

## 1. Trạng thái hiện tại

Discovery could not conclude from what it could find. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The gap is real: a consumer claim passes only with a code edge into the provider or with the contract path written in a file the consumer owns. Which mechanism should cover exec, request, event and data consumption is not settled, and the answer changes the model contract and what the land gate refuses.

**Open: the missing point**

> Choose how a consumer reached by exec, request, event or document is proven. (A) Readers that derive each route from code and data, with no new model field; this keeps the model checked against the code but needs one rule per route, and event consumption may have no reliable static signal. (B) A declared route on the consumer claim naming an evidence file and a symbol or string the check verifies; this is one mechanism for all routes but adds a model field (parser release first, spec section 3.3) and revises settled fact 15, which says there is no exception field for a consumer reached another way. (C) No new mechanism: restore only claims that the existing path-text rule can prove and record the others as false or uncheckable; this is the cheapest but may not meet 'the check can express non-import consumption'. The repository does not choose among these.

**Evidence**

> domains/coding/rust/src/authority/check/rules.rs:461-498 - a live contract's consumer passes only with an edge from its paths into the provider's paths, or a file under its paths containing the contract path as text; otherwise consumer-without-edge
> domains/coding/rust/src/authority/model.rs:172-192 - Contract denies unknown fields and consumers is a plain list of strings, so a claim cannot carry a route or evidence
> docs/platform/component-authority/spec.md:215 - a consumer reached only through a process exec, an event stream or a data file is not listed until the check can read that edge; the gap is a backlog row
> docs/platform/component-authority/spec.md:333 - settled fact 15: 26 consumers with no edge were removed and there is no exception field for a consumer reached another way
> plans/261209-1119-component-authority-every-stage/plan.md:159 - that plan excluded a consumer-exception field under RUL104
> plans/261209-1119-component-authority-every-stage/reports/phase-02-report.md - the proposed row says to decide whether those routes should be declared consumers by a reader, not an exception field, and to raise it only after the owner picks the mechanism
> plans/261209-1119-component-authority-every-stage/reports/phase-02-mismatches.md - lists the 26 removed contract/consumer pairs and the likely exec, request, event and document routes
> plans/261219-2306-component-authority-small-fixes/plan.md:159 - p-prmd22ehtl is listed among the rows that still need design
> plans/261209-1119-component-authority-every-stage/reports/phase-02-mismatches.md - cites src/setup/instruction-projections.mjs for the packaging-distribution exec route; that file and the src directory were not found now, so some of the 26 claims may be false today and each needs rechecking

## 4. Quyết định đã chốt

None recorded by discovery.

## Hand-off

**Outcome (the item as written)**

> authority check cannot see contract consumption by exec, request, event or document
> 
> 
> # Why
> 
> The component-authority plan deleted 26 consumer claims from the model because the check only sees imports, crate edges and named paths, so contracts consumed through an exec, a request, an event or a document cannot be declared.
> 
> # Done when
> 
> The check can express non-import consumption and the deleted consumers are restored or confirmed false.
> 
> # Notes
> 
> found by the plan audit of 2026-12-11

**Open point**

> Choose how a consumer reached by exec, request, event or document is proven. (A) Readers that derive each route from code and data, with no new model field; this keeps the model checked against the code but needs one rule per route, and event consumption may have no reliable static signal. (B) A declared route on the consumer claim naming an evidence file and a symbol or string the check verifies; this is one mechanism for all routes but adds a model field (parser release first, spec section 3.3) and revises settled fact 15, which says there is no exception field for a consumer reached another way. (C) No new mechanism: restore only claims that the existing path-text rule can prove and record the others as false or uncheckable; this is the cheapest but may not meet 'the check can express non-import consumption'. The repository does not choose among these.

Source: p-prmd22ehtl
