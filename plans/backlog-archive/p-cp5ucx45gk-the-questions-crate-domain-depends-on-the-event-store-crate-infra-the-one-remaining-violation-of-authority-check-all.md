---
id: p-cp5ucx45gk
title: "The questions crate (domain) depends on the event-store crate (infra): the one remaining violation of authority check --all"
status: done
statusC: done
priority: P3
area: component-authority
workType: task
goal: p-3mb6wnhusd
ceiling: execute
created: 2026-12-20
createdBy: agent:claude-wzg5@fg-server
---

# Why

fgos coding authority check --all answers 1 violation on main: packages/questions/rust/src/lib.rs (domain) depends on packages/event-store/rust/src/lib.rs (infra), rule order-downward of the hexagon layering. It was left outside plan 261219-2306, which narrowed its criterion 4 on the owner's answer A to q-wlxtbhslmg (2026-12-20).

# Done when

authority check --all answers 0 violations: the questions-to-event-store edge goes through a port the questions crate owns, or the model records a reasoned exception through the declare door; one owning test.

# Notes

Discovered while closing plan 261219-2306. Do not touch the platform-foundations retirement here (row p-iumxmviudu).
