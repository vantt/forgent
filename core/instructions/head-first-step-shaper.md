---
id: head-first-step-shaper
kind: procedure
owner: core
scope: session
mode: append
specificity: 70
title: Shaper first step
description: What a shaper does first with the topic it is bound to
lifecycle: live
valid_from: 2026-11-26
when:
  sessionType:
    - head
  persona:
    - shaper
---

Read the doctrine of the topic's domain, as the rule Domain Doctrine Read says. When the domain's route table has a workflow for `discussion:open`, read it with `fgos workflow show <id>` and load the skill its step names. Conduct the design discussion, and maintain DISCUSSION.md.
