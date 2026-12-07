---
id: p-sted27obso
title: "Each head's own cargo directory has no space budget: one cold build is about 46 GB, so the cage in confinement-to-rust can fill the disk (runner, P1; owner 2026-12-07)"
status: proposed
priority: P1
area: runner
created: 2026-12-07
createdBy: secretary:fgos-sifj@fg-server2
---

# Why

With the cage of plan 261124-1853-confinement-to-rust each head builds in its own head-<role> cargo directory. Nothing caps or trims those directories, and one cold build is about 46 GB (figure reported by the supervisor, not measured by Miu). The disk has already run short before (p-owuhoifa2p).

# Done when

Each head's cargo directory has a stated space budget and a trim that runs without a person; a cold build in a head cannot take the disk below a floor the owner accepts. The proof names the measured size before and after.

# Notes

Owner decided 2026-12-07 (option A): land confinement-to-rust first, handle the budget as this separate row. Check overlap with p-owuhoifa2p (shared land cargo target has no budget trim) and with the umbrella plan 261207-1719-speed-stability-umbrella milestone M0 (a full disk no longer locks out releases) before planning.
