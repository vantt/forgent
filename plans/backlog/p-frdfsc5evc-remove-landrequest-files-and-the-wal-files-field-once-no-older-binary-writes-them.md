---
id: p-frdfsc5evc
title: Remove LandRequest.files and the WAL files field once no older binary writes them
status: proposed
priority: P3
area: git
workType: task
created: 2026-12-16
createdBy: agent:claude-aiwa@fg-server
---

# Why

Step A of land-trunk-transaction-only kept LandRequest.files and the WAL files field so an older binary stays compatible during rollout.

# Done when

One release after step A, both fields and their readers are gone, and an older WAL record without them still replays.

# Notes

Source: plans/261215-1220-land-trunk-transaction-only/reports/lead-261216-1709-closing-report.md, Named follow-ups. Opened by the HNR/LTTO integration session at the owner's request, 2026-12-16.
