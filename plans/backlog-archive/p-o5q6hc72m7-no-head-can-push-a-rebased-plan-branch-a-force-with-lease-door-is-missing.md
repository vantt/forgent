---
id: p-o5q6hc72m7
title: "No head can push a rebased plan branch: a force-with-lease door is missing"
status: done
statusC: done
priority: P2
area: session-host
workType: task
parent: p-hfcsr32zyt
goal: p-xhbbdcvpct
ceiling: execute
created: 2026-12-16
createdBy: agent:claude-aiwa@fg-server
---

# Why

The coding doctrine rebases the plan branch on main between waves, but pushing the rebased branch needs force-with-lease and no head persona holds such a door.

# Done when

A head can push its own rebased plan branch through a door that uses force-with-lease and refuses any other ref, or the doctrine stops asking for a rebase; doctrine and permissions agree.

# Notes

Source: plans/261215-1220-land-trunk-transaction-only/reports/lead-261216-1709-closing-report.md, Named follow-ups. Opened by the HNR/LTTO integration session at the owner's request, 2026-12-16.
