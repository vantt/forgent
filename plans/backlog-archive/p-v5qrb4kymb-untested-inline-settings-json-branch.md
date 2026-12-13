---
id: p-v5qrb4kymb
title: "The inline --settings=<json> branch of head start is untested (session-host, priority P3; source: plan 261128-0942 closing report, 2026-11-28)"
status: done
priority: P3
area: session-host
created: 2026-11-29
---

# Why

src/session-host/head-start.mjs:316: the merge of statusLine and promptSuggestionEnabled false is proven only for the two-argument form (test/session-host/head-start.test.mjs:312). A binding that passes --settings=<json> runs unproven code.

# Done when

A test proves the merge for the inline form, in the file that owns head-start.

# Notes

Source: plans/261128-0942-session-type-submits-enter/reports/closing.md, debt item 8. It blocked no criterion of that plan.

Done by plan 261204-1134-tiers-0-8-late-rows phase 4, landed at 159a6593e6 (2026-12-04). The inline form now has its own case beside the two-argument one: it asserts the same merged object (existing key kept, `statusLine` command and `promptSuggestionEnabled: false` added) and that the argument stays one `--settings=` element; `mergeClaudeLaunchSettings` itself needed no change. Proof `a head launch merges statusLine and promptSuggestionEnabled=false into an inline --settings=<json> argument`.
