---
id: p-qgb3hetbef
title: "Trunk red: the doc-health live self-check fails on main with 39 findings, mostly platform docs naming deleted src files"
status: done
statusC: done
priority: P2
area: unplaced
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-16
createdBy: supervisor:fgos-7ozl@fg-server2
---

# Why

On main 96ff21f04f (2026-12-16) the test `live self-check: every repository platform doc passes every doc-health rule` (test/scripts/doc-health.test.mjs) fails with 39 findings: 37 dead-reference and 2 unknown-verb (`submit`). Most targets are files under src/workflow, src/intake, src/state and src/runner, such as src/workflow/runner.mjs (9 findings); docs/platform/workflow/spec.md holds 14 of the findings. Commits that deleted such files include 8841d6acb0 (src/workflow), 471aa547aa (src/intake) and e12649b6f1 (porting state). The platform specs therefore describe code that no longer exists, and every plan's closing gate meets this red.

# Done when

The live self-check passes on main, with each reference pointed at the code that now owns the behaviour or the stale statement removed, and no doc-health rule or exemption loosened to get there.

# Notes

Owner: the lead that takes this row. Each statement must be checked against its current owner, so this is not a path rename. List the findings with: node --test --test-name-pattern='every repository platform doc' test/scripts/doc-health.test.mjs. Reported by the lead of plan 261216-1503-rows-duplicate-threshold-measured-with-advice (event b3740cbfd05b2f08) and re-measured on main by the supervisor.
