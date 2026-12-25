---
id: p-3ycelhhfa5
title: A land that changes doctor row scopes leaves a stale test the land gate does not select
status: done
statusC: done
priority: P2
area: unplaced
workType: task
goal: p-youvpexrrb
ceiling: execute
created: 2026-12-11
createdBy: agent:claude-jpko@fg-server2
---

# Why

Commit c632d8984c moved workflow-case-bindings to project scope, so it no longer stops a release; test/rust-host/closing-block.test.mjs still expected it in the failing list. The land gate runs only the tests it maps to the changed files, so it passed, and the first full release gate on main failed on it (6487 pass, 1 fail). Fixed on main by e82930d61d (the test now fails two release-scope rows).

# Done when

The test selection maps a change to packages/distribution/contracts/doctor-registry.v1.json to the init closing-block test, or a rule keeps that proof next to the registry, so a scope change cannot reach main with a stale test.

# Notes

incident of 2026-12-11; closes with the same root as the row about lands the gate does not see; the fix itself is already on main
