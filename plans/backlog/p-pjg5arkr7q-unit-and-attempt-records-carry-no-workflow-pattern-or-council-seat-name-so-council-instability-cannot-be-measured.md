---
id: p-pjg5arkr7q
title: "Unit and attempt records carry no workflow, pattern or council seat name, so council instability cannot be measured"
status: proposed
priority: P2
area: workflow
created: 2026-12-08
---

# Why

`plans/261208-1153-p1-stability-and-ci-group2/reports/council-instability.md`: `fgos.workflow` is absent on all 103 unit records and `fgos.persona` on all 100 attempts. No council seat name exists in the store, so the two council definitions (`council-attempts-by-outcome`, `council-retry-share`) answer for every run attempt, not for councils.

# Done when

Unit and attempt records name the workflow, pattern and council seat when one applies, and the two council definitions filter to councils and answer with real counts.

# Notes

Source: `plans/261208-1153-p1-stability-and-ci-group2/reports/council-instability.md`, ranked cause 3. Follow-on of p-24dxhwq7zr. Owning component: observe / workflow run records.
