---
id: p-p5bxw6kxfy
title: A release whose checks pass is rolled back when the main checkout moves while it runs
status: proposed
area: packaging-distribution
workType: task
created: 2026-12-23
createdBy: supervisor:fgos-5rtm@fg-server
---

# Why

Release ticket c-114265-1798046046717 (2026-12-24, 50 minutes) staged the tree of df47d0e56e with every check green. At 00:33 the main checkout caught up to 44cd377250, whose range changes workflow payload files (da629a0634, 7c0883a5e0). At 00:55 the apply step refused on the readiness check active-release-matches-checkout (changed=8, missing=2, extra=1), so the release was rolled back, and the rollback failed the same check (changed=56). On a busy trunk a run of this length can lose this race again, and each loss costs the whole run.

# Done when

A release whose checks passed activates when the main checkout moves to a later commit during the run, and a rollback to the previous release is not reported unhealthy only because the checkout is newer. A payload that differs from the commit it was staged from is still refused.

# Notes

Seen in the ticket log .fgos/runtime/head-tickets/supervisor-forgent/c-114265-1798046046717.log. Related: p-455xuspko7, another case of the install readiness check refusing a passing release.
