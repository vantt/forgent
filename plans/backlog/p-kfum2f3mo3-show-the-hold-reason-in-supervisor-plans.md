---
id: p-kfum2f3mo3
title: Show the hold reason in supervisor plans
status: proposed
priority: P3
area: supervisor
workType: task
created: 2026-12-17
createdBy: agent:claude-aiwa@fg-server
---

# Why

fgos supervisor plans shows admissible: false without the reason, although the host already computes it (for example held-no-ceiling). The owner has to read wake spans or query metrics to learn why a plan is held.

# Done when

Each non-admissible plan row in fgos supervisor plans (text and --json) carries the computed hold reason; one test owns it.

# Notes

Idea from plans/261205-2218-work-pull-one-order-for-preparation-and-admission/reports/closing-261217-0350-work-pull.md. RUL104 feature idea: owner chose B (build) on the plan's ideas 2026-12-17 for the guards set; this one stays a proposed row for the owner to order.
