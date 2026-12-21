---
id: p-prmd22ehtl
title: authority check cannot see contract consumption by exec, request, event or document
status: proposed
priority: P3
area: component-authority
workType: task
goal: p-3mb6wnhusd
ceiling: execute
created: 2026-12-11
createdBy: agent:claude-jpko@fg-server2
---

# Why

The component-authority plan deleted 26 consumer claims from the model because the check only sees imports, crate edges and named paths, so contracts consumed through an exec, a request, an event or a document cannot be declared.

# Done when

The check can express non-import consumption and the deleted consumers are restored or confirmed false.

# Notes

found by the plan audit of 2026-12-11
