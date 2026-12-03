---
id: p-eiach6wsc2
title: Setting a plan done through a paths land marks every source row of the plan done, even rows its closing report keeps open
status: proposed
priority: P2
area: supervision
created: 2026-12-03
createdBy: lead:fgos-42q6@fg-server2
---

# Why

On 2026-12-03 the lead of plan 261203-0800 landed only plan.md (status done) and its closing report with fgos land --paths; commit 0fd51f0b0e also changed 31 plans/backlog rows to status: done, including p-w26qcthj37, p-7ww4jlg745, p-jjusaqtge3 and p-d2dc4f2e, which the plan branch had deliberately left proposed with a reason. A lead cannot correct them (backlog read-only, session write not granted), so open work silently disappears from the backlog.

# Done when

A plan close leaves a source row open when the row (or the plan) says it stays open, or refuses and names the rows instead of rewriting them; a test owns it.

# Notes

Evidence: git show --stat 0fd51f0b0e (34 files for a 2-path land); rows were proposed at f81fd9d509. Fix of the four rows raised to the supervisor as event 70dcc6b68f201d64.
