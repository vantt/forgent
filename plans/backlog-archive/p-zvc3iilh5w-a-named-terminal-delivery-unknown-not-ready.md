---
id: p-zvc3iilh5w
title: "A named `terminal:delivery-unknown:not-ready` reason (terminal-control, priority low); source: HARDEN plan review `plans/reports/review-261118-1850-harden-plan-review.md` Q2 (owner 2026-11-18: move the Additions to backlog); origin: root plan section \"Additions waiting for the owner\", found 2026-10-24"
status: done
priority: P3
area: terminal-control
created: 2026-11-18
---

# Why

A CLI whose start screen changed wording ends as a silent `delivery-unknown` (the agy banner marker was synthesized, red-team RT-11).

# Done when

Wording drift shows up in receipts as a named reason.

# Notes

Migrated from the legacy backlog table. Original status: proposed.

## Closing note

Landed in 2692fc0206; full release gate green at c5e16e68e8 (release check c-21916-1796300065412). Recorded by the supervisor on 2026-12-03.
