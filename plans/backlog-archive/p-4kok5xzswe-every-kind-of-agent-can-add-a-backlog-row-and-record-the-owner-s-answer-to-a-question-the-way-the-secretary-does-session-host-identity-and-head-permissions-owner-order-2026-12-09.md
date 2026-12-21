---
id: p-4kok5xzswe
title: Every kind of agent can add a backlog row and record the owner's answer to a question, the way the secretary does (session-host identity and head permissions, owner order 2026-12-09)
status: done
statusC: done
priority: P2
area: session-host
parent: p-hfcsr32zyt
goal: p-xhbbdcvpct
ceiling: execute
created: 2026-12-09
createdBy: secretary:fgos-z2bt@fg-server2
---

# Why

Today only head sessions can run `fgos backlog add` (it needs a head Identity), and `fgos questions answer` refuses any caller with an agent CLI among its ancestors outside the secretary route. The owner ordered that every kind of agent may do what the secretary (Miu) does: file a backlog row and write down an answer to an open question. Plain agent CLIs (Claude, Codex, and others) outside a head session cannot, so ideas and answers wait on a relay through the secretary. The existing guard exists so an agent cannot answer in the owner's place; the owner has chosen to widen who may relay.

# Done when

A caller that is any agent kind, in or out of a head session, can run `fgos backlog add` and `fgos questions answer` through the same door the secretary uses; an owning test covers a non-head agent doing each. The design states how an answer written by an agent stays traceable to the owner's stated choice (who wrote it, and on whose word) so the owner-answer guard still means something. docs/platform/identity/spec.md and the question store spec match the new behaviour.

# Notes

Source: owner order to the secretary, 2026-12-09. Touches a trust boundary (who may write owner answers) and head-permissions.v1.json, which changes only through a landed code change. Needs a plan; the shaper should settle the traceability rule with the owner before code.
