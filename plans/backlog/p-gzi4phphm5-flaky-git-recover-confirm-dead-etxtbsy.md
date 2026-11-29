---
id: p-gzi4phphm5
title: "Test git_recover_confirm_dead fails with ETXTBSY under load (testing, priority P2; source: plan 261128-0942 closing report, 2026-11-28)"
status: proposed
priority: P2
area: testing
created: 2026-11-29
---

# Why

apps/fgos/tests/git_recover_confirm_dead.rs:141 fails with ETXTBSY under load; it passed 3 of 3 alone, and it also failed another plan's gate (ticket c-73499-1795849237133).

# Done when

The test passes under load: it copies the binary the way spawn_named_copy does in packages/mailbox/rust/store/tests/verbs.rs (install in its own process).

# Notes

Source: plans/261128-0942-session-type-submits-enter/reports/closing.md, debt item 1. It blocked no criterion of that plan.
