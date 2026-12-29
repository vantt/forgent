---
id: ds-b57k32hjv5
title: "Discovery: Rename the supervision event queue to 'attention queue' and its events to 'attention items'; keep the name Event Store (supervision, priority low; source: owner decision in ds-64l3h22msc, 2026-11-27 16:31)"
status: settled
source:
  - p-bmrmckasdn
created: 2026-12-24
case: wf-run-1798156045228-ae601bd4
---

# Discovery: Rename the supervision event queue to 'attention queue' and its events to 'attention items'; keep the name Event Store (supervision, priority low; source: owner decision in ds-64l3h22msc, 2026-11-27 16:31)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Wording-only rename of the supervision queue to 'attention queue' and its entries to 'attention items' (D4). Verb names, flags, JSON keys, reason codes and the persisted supervision.event-* types are identifiers and stay; the Event Store keeps its name.

## 4. Quyết định đã chốt

**D1**

> D4 (ds-64l3h22msc, settled): keep 'Event Store'; the supervision event queue becomes the 'attention queue' and its rows 'attention items'.

**D2**

> Change prose, comments, CLI help and human-readable output; keep machine identifiers (event types in published refs, verbs, flags, JSON keys, reason codes).

**D3**

> Regenerate rendered skill and agent copies from core/ rather than editing them by hand; leave history (docs/history, CHANGELOG.md, past plans) as written.

## Hand-off

**Outcome (the item as written)**

> Rename the supervision event queue to 'attention queue' and its events to 'attention items'; keep the name Event Store (supervision, priority low; source: owner decision in ds-64l3h22msc, 2026-11-27 16:31)
> 
> 
> # Why
> 
> The owner decided on 2026-11-27 16:31 (in discussion ds-64l3h22msc-gateway-cluster) to keep the name Event Store for the log store, and to rename the supervision event queue so that the two are not confused. The gateway-cluster shaper raised it as separate work (event ae993b34282b2832), because it is not part of the gateway design.
> 
> # Done when
> 
> Specs, skills, CLI help and output call the supervision queue the "attention queue" and its entries "attention items"; the Event Store keeps its name; no stale term remains in maintained docs.
> 
> # Notes
> 
> Filed by the supervisor from a coordination-help event. Decision record: plans/discussions/ds-64l3h22msc-gateway-cluster/DISCUSSION.md section 4.

**Verify command**

> ! git grep -niwE 'event queue|supervision queue|supervision events?' -- core apps packages docs/platform .agents .claude plugins && cargo test -p fgos-agent-start-context goldens && cargo test -p fgos-supervision

**Evidence**

> plans/discussions/ds-64l3h22msc-gateway-cluster/DISCUSSION.md:117 - D4 fixes both new terms and keeps Event Store
> plans/261204-0825-tier-8-delivery/plan.md:129 - earlier scoping: text rename across skills, agent yaml, goldens and command manifest; no behaviour
> packages/supervision/rust/src/queue.rs:1 - the queue is described as 'the supervisor's event queue' over Event Store truth
> packages/host-runtime/contracts/command-manifest.json:2555 - CLI help says 'supervision events'
> apps/fgos/src/wiring/doctor/supervision.rs:62 - doctor output says 'the event queue is unreadable'
> docs/platform/host-invocation-routing/architecture/external-provider-protocol.md:134 - 'event queues' there is unrelated and must not be renamed

Source: p-bmrmckasdn

discussion: settled
