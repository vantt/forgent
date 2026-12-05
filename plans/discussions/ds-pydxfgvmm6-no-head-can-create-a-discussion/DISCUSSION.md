---
id: ds-pydxfgvmm6
title: "No head can create a discussion for a ready backlog row"
status: settled
source:
  - p-7voq66pfrn
created: 2026-12-05
planner: head:planner-ds-pydxfgvmm6
host: fg-server2-jdp2bv
---

discussion: settled

Seeded by hand by lead:SUPERVISOR on 2026-12-05 at 22:00, which is the gap this topic fixes. No shaping round is needed: the problem and the done condition are in backlog row p-7voq66pfrn.

## Owner order

2026-12-05 21:16 (plans/standing-orders.md): p-7voq66pfrn gets one small separate plan that runs before the head-permission group (p-6ock5utzfd and its group). 21:56: write it now so it can take the slot plan 261204-1306 frees, provided its footprint does not overlap plan 261205-0611.

## Problem

A planner binds only to a directory under `plans/discussions` that holds a DISCUSSION.md (`discussionOfHead`, `src/session-host/head-plan.mjs`). No head can create one: the secretary's `fgos session write` refuses a new file (`path-not-granted`), and a shaper cannot be started without a directory either. So a settled backlog row that needs no shaping cannot reach a planner unless someone seeds a discussion by hand. It blocked p-vnsigyw6h7 (2026-11-22) and p-6ock5utzfd (2026-12-05).

## Done when

One door lets a settled backlog row reach a planner without a hand-seeded discussion.

## Open for the planner

The mechanism is an owner choice under RUL104 (better, not bigger). Two shapes from the row:

- A. The planner binds to a backlog row (`plans/backlog/<id>-*.md`) as well as to a discussion directory, so `fgos session start planner --name <row id>` works without a discussion.
- B. A coordinator verb (secretary or supervisor) creates the discussion directory from a row, through the mint door for the id.

Put the choice to the owner as one beyond-the-rule question before `ready`, with a recommendation, in the five-part form. Everything else is the planner's to decide. Keep the plan small: one or two code phases and an integration phase. Check the footprint against plan 261205-0611 (it writes session-host contracts and `apps/fgos/src/routing.rs`) and say how it avoids overlap.
