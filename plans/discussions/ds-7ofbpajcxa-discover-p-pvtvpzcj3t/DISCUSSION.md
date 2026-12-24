---
id: ds-7ofbpajcxa
title: "Discovery: Record each gate ask with the cases that fired and the owner's answer, so the precision of every case can be read"
status: settled
source:
  - p-pvtvpzcj3t
created: 2026-12-24
case: wf-run-1798142255011-da7461a3
---

# Discovery: Record each gate ask with the cases that fired and the owner's answer, so the precision of every case can be read

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> The gate door already computes the case ids (decide reasons) and already reads each ask's answer, so the work is to persist the ids on human-gate.asked and add a per-case read view over the projection. Self-answered asks must be marked or excluded so they do not count as default approvals.

## 4. Quyết định đã chốt

**D1**

> Derive the answer kind from the existing questions answer and the ask's approveOption; add no label field to the answer, which lives once in the questions store. This settles the row's open choice and the owner may overturn it.

**D2**

> A case id is a reason string returned by decide.

**D3**

> Record only: no case is changed or demoted automatically.

## Hand-off

**Outcome (the item as written)**

> Record each gate ask with the cases that fired and the owner's answer, so the precision of every case can be read
> 
> 
> # Why
> 
> Found by the reconciliation of discussion ds-qwsd77h3dx-iron-law-gate-human-ux (open item 13, 2026-12-18): no backlog row measures how many of the questions the gate asks were unwarranted. The umbrella p-nbgjswut6j counts how many merge-consent asks happen (25 percent of recent lands), not how many a person approved by default without change. A case in the gate table can only be judged useful or noisy from outcomes: asked, then approved at the default with no decline, or declined or changed.
> 
> # Done when
> 
> Each human-gate.asked event carries the ids of the cases that fired, and the answer carries its kind (default approve, other option, decline). A read verb or view prints, per case, the number asked, defaulted, declined and the share declined. Nothing changes a case automatically: a case with many defaulted answers and no decline is listed as a proposal for the owner to demote.
> 
> # Notes
> 
> Stage 1 of the flexible case table from p-i3g5mef3w7: record only. Stage 2 (importance tiers and demotion proposals) waits for real labels. Reads human-gate events and the questions answer; touches the human-gate stream schema (a contract: declare the version change). Owner decision needed on whether the label is a new field or derived from the existing answer option.

**Verify command**

> cargo test -p fgos-human-gate --test all && cargo test -p fgos --test supervision_verbs

**Evidence**

> packages/human-gate/rust/src/log.rs:37 - Asked has deny_unknown_fields and carries no reasons
> packages/human-gate/rust/src/ops.rs:247 - the ask record is built here without the decision's reasons
> packages/human-gate/rust/src/ops.rs:334 - merge_consent holds the decision reasons and may answer the ask itself for an owner caller
> packages/human-gate/rust/src/decide.rs:179 - risk_reasons produces the case strings
> packages/human-gate/rust/src/project.rs:171 - the projection already compares the answered option with approveOption
> apps/fgos/src/wiring/human_gate.rs:297 - a deadline default reads as an open ask, never consent
> docs/platform/human-gate/spec.md:256 - the door is the only writer of human-gate.asked
> packages/event-store/rust/src/registry.rs:139 - append refuses a schemaVersion that differs from the registration

Source: p-pvtvpzcj3t

discussion: settled
