---
id: p-6dzabks6sj
title: "Live proof: phase time rows after five plans close on the activated release"
status: proposed
priority: P2
area: observe
workType: task
goal: p-7ae65ll46p
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261218-1500-phase-time-from-work-item-phase-facts landed (40aae5280e). Its criterion 8 is provable only on an activated release: plan-owner-wait, phase-time and m2-worker-time rows must read real phase status facts.

# Done when

After a release carrying 40aae5280e activates and five plans reach done, the lead confirms plan-owner-wait, phase-time and m2-worker-time answer measured rows (not insufficient) for those plans, and notes the result on p-jt5odgcguq.

# Notes

Owner: lead. Source: plans/261218-1500-phase-time-from-work-item-phase-facts/reports/lead-261218-1756-closing-report.md.
