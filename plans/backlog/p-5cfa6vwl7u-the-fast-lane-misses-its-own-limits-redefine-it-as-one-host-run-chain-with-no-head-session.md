---
id: p-5cfa6vwl7u
title: "The fast lane misses its own limits: redefine it as one host-run chain with no head session"
status: proposed
area: supervision
workType: task
created: 2026-12-22
createdBy: agent:claude-fyno@fg-server2
---

# Why

The 2026-12-22 trial of a one-test fix took about 45 minutes, about 5 runs and 5 commits against limits of 2 sessions and 3 commits, and about two thirds of the time was validation, verification and machinery.

# Done when

A small code row goes from one command to main within 20 minutes with no owner answer and no head session, keeps one independent diff review and the no-new-red rule, or stops with one line and gives the row back.

# Notes

Proposal: plans/reports/fast-lane-261222-1724-redefinition-proposal.md. Awaits the owner's choice. Numbers: p-blfp65bwfp.

Built but never landed (checked 2026-12-29): branch fast-lane-host-chain on origin, tip c43b56e036, six commits of 2026-12-22 that run the fast lane as one host-driven command (apps/fgos/src/wiring/supervision/fast_lane.rs, packages/supervision/rust/src/fast_lane.rs and tests). About 2444 commits behind main and not re-tested. Main has since taken another road for the same lane (60a8579fee, 2026-12-25: a lead that writes its own plan branch), so reuse it as design and test material, not by merging.
