---
id: p-fhxfsd54ox
title: "The head request door refuses a second verb with a bare busy: it neither queues nor says what holds the slot"
status: proposed
area: supervision
workType: task
created: 2026-12-31
createdBy: shaper:fgos-lnvo@fg-server
---

# Why

A head's request door runs one verb at a time and refuses any other verb at once with `busy` and no detail (packages/run-supervisor/rust/src/head_request.rs, the compare_exchange that returns refused("busy")). On 2026-12-31 a `session save` whose client was cut kept the only slot of a shaper head, so every later save answered `busy`; the head could not tell what held it or for how long, and could only retry blind.

# Done when

A second verb from the same head waits a bounded time for the slot instead of being refused at once. When the wait runs out, the refusal names the verb holding the slot and since when. A verb whose client was cut releases the slot, or its outcome can be read by the head. A test covers each case.

# Notes

Found while shaping discussion ds-qrbrstb7ej (p-e5hfbk7yuj), review-agent-flow.md; not part of that design. The refusal of too large answers is already tracked by p-ygiuqi3y2e, p-3zmm5jihmg and p-sjjghrvsnu.
