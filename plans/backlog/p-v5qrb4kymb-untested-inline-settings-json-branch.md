---
id: p-v5qrb4kymb
title: "The inline --settings=<json> branch of head start is untested (session-host, priority P3; source: plan 261128-0942 closing report, 2026-11-28)"
status: proposed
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
