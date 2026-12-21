---
id: p-qlvkwmdpql
title: "The verification and eval engine gets a separate plan for its phase 5: the judge and its calibration, split out of plan 261201-2353 and opened again after the architecture gate has landed"
status: proposed
priority: P2
area: unplaced
goal: p-7ae65ll46p
ceiling: execute
created: 2026-12-07
createdBy: secretary:fgos-tmsv@fg-server2
---

# Why

The shaper of plan 261201-2353-verification-eval-engine split phase 5 out of the plan, as its discussion records: the judge and its calibration are not approved ahead of the Rust rewrite, four ideas are not done, and the work reopens only after the architecture gate has landed. Phase 5 is withdrawn in the plan and its acceptance criterion 8 went with it; phases 6 and 8 no longer depend on it.

# Done when

A plan of its own exists for the judge and its calibration, written after the architecture gate has landed, with phases 4 and 6 of the main plan rewritten in Rust first. It answers the three open points in section 8.6 of the discussion: whether an independent run counts in the quota ledger, whether Observe can express pass^k, and how agent and instruction versions are identified.

# Notes

Source: the report of the shaper session on fg-server (branch verification-eval-engine/council-review, commit a8308014c2, two files, documents only), relayed by the owner. Standing order 2026-12-07 10:40 puts features after blockage, stability and speed, so this is not a Tier 1 row. The branch still has to be landed from fg-server2 and the main plan stays draft.
