---
id: p-rqjll5ndfd
title: Two git addon builds can overlap when the keeper dies between two writes
status: proposed
area: supervision
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-vm7v@fg-server2
---

# Why

The keeper rebuilds a missing or stale git addon of the main checkout. The closing report names a window: if the keeper dies between two writes, a second build can start beside the first. The cost is one wasted build, no corruption.

# Done when

A keeper restarted after dying at that point does not start a second addon build while the first still runs, or the case is recorded as accepted in the supervision spec.

# Notes

Low cost; stated by the lead and not reproduced here. Closing report: plans/261223-0703-heads-ask-less-and-the-machine-tidies/reports/lead-261223-2054-heads-ask-less-closing.md.
