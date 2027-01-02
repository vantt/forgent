---
id: p-lbmjxsrhaq
title: "No claude 2.1.332 test vector for a multi-line draft cut off with an ellipsis (testing, priority P3; source: plan 261128-0942 closing report, 2026-11-28)"
status: done
priority: P3
area: agent-protocol
created: 2026-11-29
---

# Why

The terminal vectors have no capture of a multi-line draft whose promptText is cut off with three dots.

# Done when

A vector of that capture exists and the composer_state test reads it.

# Notes

Source: plans/261128-0942-session-type-submits-enter/reports/closing.md, debt item 7. It blocked no criterion of that plan.

## Closing note

Landed in 3bb09c1328; full release gate green at c5e16e68e8 (release check c-21916-1796300065412). Recorded by the supervisor on 2026-12-03.
