---
id: p-5do4tjndix
title: A question by note also compares the notes the asked note links to, and two processes opening one space together cannot both restart its index
status: proposed
priority: P3
area: semantic-search
workType: task
created: 2026-12-16
createdBy: secretary:fgos-gfvs@fg-server2
---

# Why

Two known limits of semantic search found by the independent review of plan 261210-1810-semantic-search-space and written in the spec's Known limits. First, a question by note never returns a note that the asked note links to, because the engine leaves linked notes out, so a row or rule unit that links to its original is never compared with it. Second, two processes that open one space at the same moment, right after its pack or fixed profile changed, can both start the index over, because no lock surrounds the digest check.

# Done when

A question by note compares the asked note with the notes it links to, or the spec states that this cannot be done and why; opening one space from two processes at once starts the index over exactly once, proven by a test that opens it twice together after a profile change.

# Notes

Source: plans/261210-1810-semantic-search-space/reports/integration.md, Named debt 4. Debt-ok of criterion 13's plan; priority low.
