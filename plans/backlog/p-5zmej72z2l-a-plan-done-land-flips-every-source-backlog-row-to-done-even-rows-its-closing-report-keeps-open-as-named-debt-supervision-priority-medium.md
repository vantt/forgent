---
id: p-5zmej72z2l
title: A plan-done land flips every source backlog row to done, even rows its closing report keeps open as named debt (supervision, priority medium)
status: proposed
priority: P2
area: supervision
created: 2026-12-07
createdBy: supervisor:fgos-isz5@fg-server2
---

# Why

Plan 261205-1653 commit 31c7af96bd set 9 source rows to done while its closing report lists them open (debt or waiting on owner writes, e.g. p-sejldapfcy, p-wwegrs5c6e). The supervisor had to restore them by hand on 2026-12-08; unnoticed, open debt disappears from the backlog.

# Done when

Closing a plan sets a source row to done only when the plan (or its closing report) says so, and a row named as debt stays open; one proof covers it.

# Notes

Restored rows: k4tf5aerpc lkankv25yz wwegrs5c6e sejldapfcy vyzy7isj3z mqxnwwhnf4 eiwz6yypdg gjurdvd6a7 5d2e1c9a.
