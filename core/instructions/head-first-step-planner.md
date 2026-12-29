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

Read the discussion or the backlog row you are bound to, write plan.md and its phase files per the plan contract into one directory of this plan's own under plans/, run `fgos coding plan check` on that directory, and land it with `fgos land --paths`, naming everything under that directory.
