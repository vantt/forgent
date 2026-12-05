---
id: p-jsmlktofj4
title: "`test/architecture.test.mjs` case A4 is red on main with no owning plan (tests, priority high; source: closing note of plan 261121-2110-component-authority-doors)"
status: done
priority: P1
area: unplaced
created: 2026-11-24
---

# Why

The doors plan reports 94 of 95 architecture cases passing, with A4 red on main and unchanged by the plan. It left A4 open, outside the plan. No backlog row names it, and `p-4nmomwje7j` lists other tests.

# Done when

The cause of A4 is proven and the test is green on main by a fix to production code or the fixture, not by weakening the case.

# Notes

Closed with evidence by plan 261204-1134-tiers-0-8-late-rows: architecture case A4 is green under npm test; its cause was the addon staging the suite does at start (plans/261121-2110-component-authority-doors/reports/delete-source.md:97); full gate c-27509 at 2eb846e9e3 green.
