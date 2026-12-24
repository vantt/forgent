---
id: p-vjhhpa43rg
title: Live proof of criterion 10 of the free agent slots plan, 24 hours after the release that carries it is activated
status: proposed
area: supervision
workType: task
waitingOn: owner:supervisor
created: 2026-12-24
createdBy: supervisor:fgos-gpcz@fg-server
---

# Why

Plan 261222-1321-free-agent-slots-per-machine landed on main as b43b69343e on 2026-12-24. Its criterion 10 can only be proved on an activated release, so the plan closes with this one named follow-up, owner supervisor (plans/261222-1321-free-agent-slots-per-machine/reports/closing-report.md).

# Done when

On the activated release: (1) `fgos slots --json` shows a level that changed at least once from real disk pressure; (2) a claim hinted to a machine that publishes 0 free leads was taken by the other machine, read with `fgos backlog show`; (3) a confined worker's test run appears in <stateRoot>/capacity/runs.jsonl. The three observations are written in the plan's reports directory.

# Notes

Due 24 hours after activation. Activate on fg-server and fg-server2 close together: a machine on the old release publishes no free number and is passed over. Check (2) is also the live half of p-ylxxt3ehx3.
