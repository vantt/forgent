---
id: p-imjrhho52c
title: A supervisor-wake-failed watcher row cannot name the failing error, because Observe has no latest-value aggregate for an attribute
status: proposed
priority: P3
area: supervision
workType: task
created: 2026-12-20
createdBy: agent:claude-wzg5@fg-server
---

# Why

Plan 261220-1401 criterion 9 wanted the wake-failed row to carry the error text. The row is built from an Observe query, and Observe offers counts but no latest:<attr> aggregate, so the text stays only in the wake record. Found while closing that plan.

# Done when

Observe answers a latest:<attr> aggregate; the supervisor-wake-failed definition uses it so the raised row names the error; one owning test in packages/supervision/rust/tests/definitions.rs.

# Notes

Discovered while closing plan 261220-1401. The wake record already holds the bounded cause (phase 01).
