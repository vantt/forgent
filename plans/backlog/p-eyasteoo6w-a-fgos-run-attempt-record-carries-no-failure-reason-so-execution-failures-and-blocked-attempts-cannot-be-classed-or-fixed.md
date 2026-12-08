---
id: p-eyasteoo6w
title: A fgos.run.attempt record carries no failure reason, so execution failures and blocked attempts cannot be classed or fixed
status: proposed
priority: P2
area: observe
created: 2026-12-08
createdBy: supervisor:fgos-av2w@fg-server2
---

# Why

The measured report `plans/261208-1153-p1-stability-and-ci-group2/reports/council-instability.md` (2026-12-08) found 100 run attempts, 49 not passing: 27 `execution-failure` (12 deepseek, 6 openai, 7 claude) and 13 `blocked`. None of them records why, so the top causes of wasted seat time cannot be ranked: execution failures hold 55% of attempt wall time and 77% of the input tokens that have a count.

# Done when

An attempt record names a failure reason (a small closed set), the metrics query can group by it, and the report can rank causes of non-passing attempts from real records.

# Notes

Source: `plans/261208-1153-p1-stability-and-ci-group2/reports/council-instability.md`, ranked causes 1 and 2. Follow-on of p-24dxhwq7zr, which stays proposed until this and the two sibling rows land. Owning component: observe / ops-metrics record shape.
