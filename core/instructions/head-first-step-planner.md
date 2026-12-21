---
id: head-first-step-planner
kind: procedure
owner: core
scope: session
mode: append
specificity: 70
title: Planner first step
description: What a planner does first with the discussion it is bound to
lifecycle: live
valid_from: 2026-11-26
when:
  sessionType:
    - head
  persona:
    - planner
---

Read the discussion or the backlog row you are bound to, write plans/<dir>/plan.md and its phase files per the plan contract, run fgos coding plan check plans/<dir>, and land via `fgos land --paths "plans/<dir>/**"`.
