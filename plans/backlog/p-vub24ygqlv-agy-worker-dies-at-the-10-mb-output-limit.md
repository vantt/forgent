---
id: p-vub24ygqlv
title: "An agy worker dies when its output reaches the 10 MB limit and the Unit fails without a usable result (execution, P1; source: owner order, 2026-11-30)"
status: done
priority: P1
area: execution-core
created: 2026-11-30
---

# Why

An agy worker whose output reaches the 10 MB limit dies, and the Unit fails with no usable result or clear cause, wasting the whole run.

# Done when

An agy worker no longer dies at the 10 MB output limit (the output is bounded or drained so the worker keeps running), or the Unit fails with the limit named as the cause; a test proves the large-output path.

# Notes

Opened by the secretary on the owner's order, 2026-11-30. The shaper or lead gathers the concrete evidence (run id, log) before planning.

Supervisor, 2026-12-01: the pi driver (DeepSeek) hits the same cap. Units unit-run-1796101684880-cb7ae0c2 and unit-run-1796101675710-7a05e3c1 (plan 261201-1203, phases 1 and 2) settled execution-failure / infra-exec-failed with no edits kept; their lead traced the flood to about 27,000 streamed thinking events in the pi transport, not command output. Plan 261201-1157 hit the DeepSeek stdout cap the same day. So the limit is per-transport, not agy-only.

Supervisor, 2026-12-01 21:45: three more DeepSeek units of plan 261127-1247 (unit-run-1796129731112-5a79bd6e, unit-run-1796130212013-699231d6, unit-run-1796134946804-ad2774e7) died the same way: gate-exit stoppedBy output-limit, stdout.log about 10.0 MiB of per-token message_update lines, after 7-18 min. Each was a gemini provider-limit failover, so every failover to DeepSeek on a long unit is lost time until this is fixed.

Full release gate green at f0681ab4c9 (release check c-89924-1796334194429), plan 261204-0028 tier 5. Landed in 92a43ab255 on the named-limit branch: an output-limit stop settles blocked with cause output-limit (tests/settlement.rs). The agy byte meter itself needs an agy run record.
