---
id: p-cgsag7jzju
title: Give the test tooling scripts a component owner
status: proposed
priority: P3
area: component-authority
workType: task
goal: p-3mb6wnhusd
ceiling: execute
created: 2026-12-17
createdBy: agent:claude-aiwa@fg-server
---

# Why

Plan 261215-1236 criterion AC8 wanted a test-tooling component, but scripts/ is not a coverage root: a live component there fails status-without-code, and covering scripts/ adds 74 unowned files. The owner chose on 2026-12-17 to keep this as named debt.

# Done when

scripts/run-tests.mjs, scripts/test-affected.mjs and scripts/lib/test-*.mjs belong to a component that the authority check covers, or they are retired with the Node test runner.

# Notes

Source: plans/261215-1236-coding-pack-and-authority/reports/closing-261217-0551-coding-pack-and-authority.md, named debt. Revisit after plan 261215-1327 settles the test runner.
