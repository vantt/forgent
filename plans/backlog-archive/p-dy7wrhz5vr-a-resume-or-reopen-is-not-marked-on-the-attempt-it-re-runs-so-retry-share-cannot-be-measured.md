---
id: p-dy7wrhz5vr
title: A resume or reopen is not marked on the attempt it re-runs, so retry share cannot be measured
status: done
priority: P2
area: observe
created: 2026-12-08
createdBy: supervisor:fgos-av2w@fg-server2
---

# Why

`plans/261208-1153-p1-stability-and-ci-group2/reports/council-instability.md`: only 2 of 100 attempts carry `fgos.fallback`; retries and resumes are not marked, so the retry share definition (`council-retry-share`) understates repeated work and the share lost to retries is unmeasured.

# Done when

An attempt that re-runs earlier work (resume, reopen, retry) says so and names the attempt it re-runs; `council-retry-share` counts them.

# Notes

Source: `plans/261208-1153-p1-stability-and-ci-group2/reports/council-instability.md`, gaps list. Follow-on of p-24dxhwq7zr. Owning component: observe / run attempt record.

Closed by `2fc660b6eb` (plan 261209-0854-heads-records-and-doctor, phase 1): an attempt that re-runs a predecessor carries the mark and names it, and `council-retry-share` counts it. Only `resume` has a real re-run path; `reopen` and `retry` were named non-goals and are not marked.
