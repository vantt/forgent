---
id: p-geotwljkx4
title: Decide from measurements whether verify should skip tests already green with unchanged inputs, once tests run in parallel
status: proposed
area: coding-pack
workType: task
source:
  - discussion:ds-manamp7ukt
created: 2026-12-29
createdBy: shaper:fgos-rxcx@fg-server
---

# Why

The owner deferred this on 2026-12-29 (discussion ds-manamp7ukt, the decision to defer it). A test that passed at the unit or phase level runs again at the plan level even when none of its inputs changed. A simulation on fg-server found 25 to 46% of Rust test file runs repeatable this way. An independent advisor found false-green risks, and by calculation parallel runs bring 33 minutes of test time to about 4 to 8, after which skipping would save only about 1 to 4 minutes more. That calculation is not measured.

# Done when

After parallel test runs are on, the owner has a report with the share of wall time that skipping would save, the p50 test time of a verify, and how many same-input reruns contradicted an earlier green; and the owner has chosen to build it or drop it. If built, it follows the safe switch-on conditions of the discussion's section 6.

# Notes

Wait for: per-test results recorded with the inputs of that run, a complete input list (p-cgys5qk6a2), one build directory per worktree (p-7uqio5zlge) and parallel runs (p-4kherrsc7g). Suggested marks for worth building: at least 30% of wall time saved and p50 test time still above 10 minutes. Conditions already drafted: at least 7 days and 1,000 same-input reruns with no contradiction, 5% of skips always rerun, automatic switch-off on one contradiction. Known trap: an input list shared across branches gives a false green, so each green result keeps the list of its own run (section 3, F1). Source: plans/discussions/ds-manamp7ukt-land-queue/DISCUSSION.md, sections 3 (advisor table), 6 and 7. Related: p-ly3lpnt4xk.
