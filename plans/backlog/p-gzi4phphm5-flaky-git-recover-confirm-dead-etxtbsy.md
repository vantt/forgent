---
id: p-gzi4phphm5
title: "Test git_recover_confirm_dead fails with ETXTBSY under load (testing, priority P2; source: plan 261128-0942 closing report, 2026-11-28)"
status: proposed
priority: P2
area: unplaced
created: 2026-11-29
---

# Why

apps/fgos/tests/git_recover_confirm_dead.rs:141 fails with ETXTBSY under load; it passed 3 of 3 alone, and it also failed another plan's gate (ticket c-73499-1795849237133).

# Done when

The test passes under load: it copies the binary the way spawn_named_copy does in packages/mailbox/rust/store/tests/verbs.rs (install in its own process).

# Notes

Source: plans/261128-0942-session-type-submits-enter/reports/closing.md, debt item 1. It blocked no criterion of that plan.
- 2026-11-29: it now blocks releases. Release ticket c-1304895-1795913325349 (main b0fb7c69f0, 01:07Z) went red at `cargo test --workspace` with only this test failing (ETXTBSY at line 141). The earlier red at 00:13Z (ticket c-3793525-1795910070177) was green on a rerun, which fits the same flake. The supervisor holds further releases until this test is fixed or quarantined by its owner.
