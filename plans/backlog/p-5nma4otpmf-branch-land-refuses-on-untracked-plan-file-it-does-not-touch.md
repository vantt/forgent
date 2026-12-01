---
id: p-5nma4otpmf
title: "A branch land refuses main-checkout-dirty-overlap because of an untracked file in the plan directory of the main checkout, even when the branch does not touch that file (land, priority P2; source: head:supervisor-forgent from plan 261128-2236 closing report, 2026-11-29)"
status: proposed
priority: P2
area: git
created: 2026-11-29
---

# Why

The plan 261128-2236 lead reported that a branch land was refused `main-checkout-dirty-overlap`. The cause was an untracked file in the plan directory of the main checkout, and the branch did not touch that file. The lead worked around it by landing the plan-directory files with a paths land first. Leads keep untracked reports in their plan directory in the main checkout, so any lead can hit this refusal.

# Done when

A branch land refuses for a dirty main-checkout path only when the branch writes that path. If the refusal must stay wider, it names the path and the reason. A test covers an untracked plan-directory file that the branch does not touch.

# Notes

Evidence: `plans/261128-2236-watcher-tick-reads-queue-once/reports/lead-261129-0224-watcher-tick-closing.md`, section "Notes for the platform". Related row: p-j34i2oxhkr, where the same refusal blocked a shaper.
