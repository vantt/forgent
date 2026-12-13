---
id: p-xeq6vfva6j
title: Leads leave uncommitted patch and handoff files under plans/*/reports in the main checkout and plan close does not clean them (plan close, priority medium; lead:SUPERVISOR 2026-12-04)
status: done
priority: P2
area: supervision
created: 2026-12-04
createdBy: secretary:fgos-q2kg@fg-server2
---

# Why

Leads write files such as p05-uncommitted.patch and lead-*-handoff.md under plans/*/reports and never land them. There are 16 untracked now, and plan close leaves them, so the main checkout stays dirty and they pile up.

# Done when

Plan close either lands each such file as a report or removes it through the sanctioned cleanup door (never a hand rm), and names any it keeps; a test covers close with an untracked patch under reports. The checkout shows none left from closed plans.

# Notes

Scratch rule: drafts belong in .fgos/runtime/tmp, not plan reports. Owner agreed 2026-12-04 11:32 via lead:SUPERVISOR; placement goes to the planner of ds-mqxkeqf44j.

Done by plan 261204-1134-tiers-0-8-late-rows phase 6, landed at ef6f531af9 (2026-12-05). A land that turns a plan's `plan.md` `done` now lands every untracked file under that plan's `reports/` in the same commit and names them in `landed_paths` (new `leftover_reports`, through the git door), leaving other untracked files untracked — the supervisor's host step for plans already closed still waits on an activated release. Proof `a_plan_land_that_turns_done_lands_and_names_the_untracked_files_under_its_reports_only`.
