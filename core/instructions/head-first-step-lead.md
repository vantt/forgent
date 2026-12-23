---
id: head-first-step-lead
kind: procedure
owner: core
scope: session
mode: append
specificity: 70
title: Lead first step
description: What a lead does first with the plan it is bound to
lifecycle: live
valid_from: 2026-11-26
when:
  sessionType:
    - head
  persona:
    - lead
---

Find the workflow of the bound plan in its domain's route table, read it with `fgos workflow show <id>` and follow it. A plan that names no domain takes the domain of its source row, else the only domain whose table has the row; never assume one.
