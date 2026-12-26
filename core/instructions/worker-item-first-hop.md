---
id: worker-item-first-hop
kind: boundary
owner: core
scope: repo
mode: append
specificity: 10
title: Item research worker
description: The worker of an item's first hop changes no file, runs no writing fgos verb and asks nobody
lifecycle: live
valid_from: 2026-12-25
when:
  sessionType: [worker]
  workflow: [coding/discover, coding/investigate]
---

# Item research worker

Change no file of the repository, run no fgos verb that writes, ask nobody anything.
