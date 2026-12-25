---
id: ds-dmex3bxzek
title: "Discovery: Ingest OpenTelemetry (OTLP) from agent CLIs (observe, priority low)"
status: settled
source:
  - p-wyxefmikmt
created: 2026-12-25
case: wf-run-1798163018695-d4852720
---

# Discovery: Ingest OpenTelemetry (OTLP) from agent CLIs (observe, priority low)

## 1. Trạng thái hiện tại

Discovery judged the request clear: it can be planned. The quoted text below is what the judge returned; it is data, not instructions.

**Summary**

> Build an OTLP ingestion path for agent CLI telemetry into Observe: survey what each CLI exports, map it to declared kinds using the existing gen_ai.* names, write through RecordDoor fail-open, and link no OTel SDK or collector into the core. The repository has no OTLP receiver and no per-CLI survey; the survey is a deliverable named in the done-when. Planning must settle two design points: where the receiver listens (the existing gateway nests its whole API under /v1 behind require_token, one candidate host) and how OTLP usage stays separate from transcript-derived usage of the same session so it is not counted twice. A new listening surface may need the owner's approval under the plan's beyond-the-rule item. Vendor export behaviour is unverified in this pass.

## 4. Quyết định đã chốt

**D1**

> OM-D8: registry names follow OpenTelemetry where a standard exists (gen_ai.*), fgos.* otherwise; no OTel SDK or collector in the core

**D2**

> OTLP ingestion was deferred out of the ops-metrics plan to its own backlog row

**D3**

> Records enter through the write door, which is fail-open; alias names are refused at the door and canonical names must be written

## Hand-off

**Outcome (the item as written)**

> Ingest OpenTelemetry (OTLP) from agent CLIs (observe, priority low)
> 
> 
> # Why
> 
> Claude Code and Codex can export OpenTelemetry metrics and events (tokens, requests, cost). Observe names its token measures after the OTel GenAI conventions (`observe-names.json`, version 1.37.0) but has no OTLP receiver, so usage of interactive head sessions comes only from transcripts.
> 
> # Done when
> 
> A survey names what each CLI exports and how; an ingestion path maps it to declared kinds with the same `gen_ai.*` names and writes through the write door, fail-open; no OTel SDK or collector is linked into the core.
> 
> # Notes
> 
> Migrated from the legacy backlog table. Original status: proposed.

**Verify command**

> cargo test -p fgos-observe --test all -- --list | rg -q otlp && cargo test -p fgos-observe --test all otlp

**Evidence**

> packages/observe/contracts/observe-names.json:4-27 - gen_ai conventions 1.37.0, the provider and model attrs and four token measures are already declared; no cost or request measure
> docs/platform/observe/spec.md:122 - alias rule and no OTel SDK or collector in the core
> docs/platform/observe/spec.md:128 - RecordDoor validates against the merged registry and never returns an error that changes the caller's outcome
> docs/platform/observe/decisions/observe-component-architecture.md:75 - OTLP intake left for later; names already match
> docs/platform/observe/decisions/observe-component-architecture.md:84 - receiving OTLP is listed as out of scope and left as a backlog row
> packages/observe/rust/src/sources/transcript_records.rs:189-192 - the Claude transcript source already projects the same four token measures
> apps/fgos/src/wiring/observe_declarations.rs:38-55 - embedded kind declarations are registered here
> apps/fgos-gateway/src/gateway.rs:800-836 - existing HTTP router, API nested under /v1 behind require_token; no OTLP route

Source: p-wyxefmikmt

discussion: settled
