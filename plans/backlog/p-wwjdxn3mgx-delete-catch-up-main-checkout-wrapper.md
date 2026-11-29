---
id: p-wwjdxn3mgx
title: "catch_up_main_checkout survives only as a never-dead wrapper for one test; move the caller and delete the wrapper (git, debt)"
status: proposed
priority: P3
area: git
created: 2026-11-29
---

# Why

packages/git/rust/tests/pending_op_liveness.rs is the only caller of the never-dead wrapper catch_up_main_checkout; it was outside the plan's footprint (L10).

# Done when

The test calls the liveness-aware door and the wrapper is deleted.

# Notes

Named debt of plan 261129-0800-landing-load-dirty-main; source: plans/261129-0800-landing-load-dirty-main/reports/lead-261129-1545-landing-load-closing.md.
