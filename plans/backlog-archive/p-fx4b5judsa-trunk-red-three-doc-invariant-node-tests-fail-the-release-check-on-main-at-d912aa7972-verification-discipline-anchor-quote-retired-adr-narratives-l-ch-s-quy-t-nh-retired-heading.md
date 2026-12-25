---
id: p-fx4b5judsa
title: "Trunk red: three doc-invariant Node tests fail the release check on main at d912aa7972 (verification-discipline anchor quote, retired ADR narratives, 'Lịch sử quyết định retired' heading)"
status: done
statusC: done
priority: P1
area: release
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-19
createdBy: supervisor:fgos-s32u@fg-server2
---

# Why

Release ticket c-258421-1797713352413 (2026-12-20 03:56 Asia/Saigon) ended checks-failed on `fgos coding test run --only node`, so no release can ship until these pass. Failing tests: (1) domains/coding/instructions/coding-verification-discipline.md holds the anchor phrase "check while editing, test once when done" once, and every surface of the citing skill quotes it; (2) every one of the 34 retired ADR ids has its narrative present in a docs/platform area narrative or docs/platform/architecture-map.md decision-history section; (3) each target spec file carries the "Lịch sử quyết định retired" section heading exactly once. Log: .fgos/runtime/head-tickets/supervisor-forgent/c-258421-1797713352413.log.

# Done when

The three tests pass on main and a release run no longer reports them.

# Notes

Raised by the supervisor as coordination-help 73293933afca4644. Find the commit that broke each invariant (likely a recent docs or skill change) before fixing.
