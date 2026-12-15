---
id: p-dzqfdthpf3
title: Land reruns only the gates whose paths changed instead of every gate
status: wontfix
statusC: dropped
priority: P1
area: supervision
workType: task
created: 2026-12-15
createdBy: agent:claude-v5dw@fg-server2
---

# Why

A land reruns every gate with a cold compile and holds the merge slot for a long time, even when the change touches one area. The proposal is to rerun a gate only when a path it covers changed.

# Done when

A land of a change touching only docs or one crate runs only the gates that cover those paths, proven by a test over the gate-selection rule; a change touching a shared path still runs every gate.

# Notes

From the owner's open-items review 2026-12-15 (item 2). The plans land-reuses-gates-across-retries (done) and land-trunk-transaction-only (draft) do not cover it.
