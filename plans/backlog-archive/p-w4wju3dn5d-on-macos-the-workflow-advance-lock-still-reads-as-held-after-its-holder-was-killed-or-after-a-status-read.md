---
id: p-w4wju3dn5d
title: On macOS the workflow advance lock still reads as held after its holder was killed or after a status read
status: dropped
statusC: dropped
priority: P2
area: workflow
workType: task
dependsOn:
  - p-ciwn2xwl4i
created: 2026-12-17
createdBy: supervisor:fgos-ksvj@fg-server2
---

# Why

Two tests in packages/workflow/rust/tests/case_state.rs fail on the cross-os (macos-latest) leg: an_advance_holder_killed_after_it_took_the_lock_does_not_block_the_next_advance (the next advance is refused as already being advanced by another process) and reading_the_advance_status_never_makes_an_advance_see_the_lock_held (a status read must never hold the advance lock). They failed the same way in two CI runs on main on 2026-12-17: 50064041541 and 50082517457. If the product behaves as the tests do, a killed workflow run on macOS could block its own resume. The cause is not known.

# Done when

The cause is proven, and both tests pass on the cross-os (macos-latest) leg without weakening them.

# Notes

Evidence: job 154441087611, panics at case_state.rs:1617 and case_state.rs:1675. Run 50064041541 was reported green by GitHub although this job failed, so a green run does not prove the macOS leg. Related: p-ciwn2xwl4i (macOS lock driver). The third macOS cargo failure in the same runs, in domains/coding/rust/tests/authority_check_verb.rs, is event-store-unsupported-platform and belongs to p-udfc3pk6f2.
