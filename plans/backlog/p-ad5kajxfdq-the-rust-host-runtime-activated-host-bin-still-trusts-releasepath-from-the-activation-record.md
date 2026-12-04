---
id: p-ad5kajxfdq
title: The Rust host-runtime activated_host_bin still trusts releasePath from the activation record
status: done
priority: P3
area: process
created: 2026-12-02
createdBy: supervisor:fgos-2k7l@fg-server2
---

# Why

packages/host-runtime/rust/src/activation.rs:22 resolves the host binary from the recorded releasePath without the checks the tier-0 one-door work put on the other resolvers, so a tampered or stale activation can point the host at an arbitrary path.

# Done when

activated_host_bin resolves through the same checked release-path door as the other host resolvers, and a proof shows a releasePath outside the release root is refused.

# Notes

Follow-up named in plan 261202-0538 closing report (plans/261202-0538-tier-0-process-and-shared-leaves-one-door/reports/lead-261203-0214-tier-0-close.md); refused earlier by backlog add as a near-duplicate while its source rows were open.

2026-12-04, plan 261203-1922: activated_host_bin refuses a release outside or equal to <state root>/releases (fa810394c8).
