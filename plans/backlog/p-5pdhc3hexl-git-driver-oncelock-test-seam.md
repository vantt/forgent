---
id: p-5pdhc3hexl
title: "Supervision land tests install a git shim through process-wide PATH because the git driver caches the git program in a OnceLock (tests, debt)"
status: done
priority: P3
area: git
created: 2026-11-29
---

# Why

packages/git/rust/src/driver.rs caches the git program in a OnceLock, so the supervision land tests must change process-wide PATH to shim git; shared state between tests.

# Done when

The driver takes the git program through a per-call or per-driver seam and the tests stop mutating PATH.

# Notes

Named debt of plan 261129-0800-landing-load-dirty-main; source: plans/261129-0800-landing-load-dirty-main/reports/lead-261129-1545-landing-load-closing.md.

Done by plan 261203-0800-tier-2-git-terminal-rotation-one-door phase 11, landed at fa735620e1 (2026-12-03).
