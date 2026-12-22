---
id: p-krw6rdtw6x
title: backlog add, backlog checkpoint and the supervisor skill agree on whether a row needs a priority
status: proposed
priority: P2
area: work-item
workType: task
created: 2026-12-21
createdBy: supervisor:fgos-hulb@fg-server2
---

# Why

On 2026-12-21 `fgos backlog checkpoint` refused every render (checkpoint-row-invalid) because rows p-y73mdm6bb5, p-j5xazjxf7x and p-ligpzmuzqz have no `priority` key. `fgos backlog add` refused a row with an empty priority (priority-unknown), but the supervisor skill says rows carry no priority because P1-P3 are retired. Rendered backlog files cannot land until this is settled. Friction signature: backlog-priority-required-mismatch.

# Done when

One rule is enforced the same way by add, import, checkpoint and the skill text. The three rows above render, and `fgos backlog checkpoint` lands.

# Notes

Raised by the supervisor on fg-server2 (help event 66dcc6184690661f). The owner's ruling on whether priority is retired decides which side moves.
