---
id: p-pvtvpzcj3t
title: Record each gate ask with the cases that fired and the owner's answer, so the precision of every case can be read
status: proposed
priority: P2
area: human-gate
workType: task
dependsOn:
  - p-i3g5mef3w7
parent: p-nbgjswut6j
goal: p-ocrjfkbirz
ceiling: execute
created: 2026-12-18
createdBy: agent:claude-c4po@fg-server
---

# Why

Found by the reconciliation of discussion ds-qwsd77h3dx-iron-law-gate-human-ux (open item 13, 2026-12-18): no backlog row measures how many of the questions the gate asks were unwarranted. The umbrella p-nbgjswut6j counts how many merge-consent asks happen (25 percent of recent lands), not how many a person approved by default without change. A case in the gate table can only be judged useful or noisy from outcomes: asked, then approved at the default with no decline, or declined or changed.

# Done when

Each human-gate.asked event carries the ids of the cases that fired, and the answer carries its kind (default approve, other option, decline). A read verb or view prints, per case, the number asked, defaulted, declined and the share declined. Nothing changes a case automatically: a case with many defaulted answers and no decline is listed as a proposal for the owner to demote.

# Notes

Stage 1 of the flexible case table from p-i3g5mef3w7: record only. Stage 2 (importance tiers and demotion proposals) waits for real labels. Reads human-gate events and the questions answer; touches the human-gate stream schema (a contract: declare the version change). Owner decision needed on whether the label is a new field or derived from the existing answer option.
