---
id: p-f5uizcjv7d
title: Live-prove fgos coding verify and a confined seat's regenerate step on the active release
status: proposed
priority: P2
area: packaging-distribution
workType: task
goal: p-nv73qllhlz
ceiling: execute
waitingOn: owner:supervisor
created: 2026-12-17
createdBy: supervisor:fgos-6kxx@fg-server2
---

# Why

Plans 261215-1236-coding-pack-and-authority and 261215-1327-coding-pack-test-and-verify closed with live proofs left to the landing session and no row holding them. On v0.2.0-rc.38 (fg-server2, 2026-12-17) `fgos coding authority check --diff origin/main` and `fgos coding test plan --base HEAD~1` already answer; the rest is unproven.

# Done when

On the active release, `fgos coding verify --base HEAD~1` on a clean checkout of main runs its declared checks and writes evidence, once outside a cage and once from a confined write seat; and one confined seat's verify.regenerate run is recorded. A refused evidence write from the cage gets its own row. One confined lead run of `fgos coding verify` also records verify evidence through its run supervisor (criterion 5 of plan 261223-2330-lead-verify-ticket), owner supervisor, due 24 hours after the release carrying 15fb8d3bf2 is activated.

# Notes

Sources: the closing reports closing-261217-0551-coding-pack-and-authority.md and closing-261217-0744-coding-pack-test-and-verify.md. Needs free disk above the 20 GiB floor.
