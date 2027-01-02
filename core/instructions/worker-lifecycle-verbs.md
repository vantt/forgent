---
id: worker-lifecycle-verbs
kind: boundary
owner: core
scope: repo
mode: append
specificity: 10
title: Worker lifecycle verbs
description: A worker calls no Work lifecycle verb unless its task-spec makes it the lifecycle driver
lifecycle: live
valid_from: 2026-12-25
when:
  sessionType: [worker]
---

# Worker lifecycle verbs

Do not call Work lifecycle verbs unless the task-spec explicitly says this Assignment is the lifecycle driver.
