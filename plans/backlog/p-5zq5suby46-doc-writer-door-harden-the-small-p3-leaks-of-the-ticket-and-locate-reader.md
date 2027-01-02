---
id: p-5zq5suby46
title: "doc-writer-door: harden the small P3 leaks of the ticket and locate reader"
status: proposed
area: documentation
workType: task
created: 2026-12-28
createdBy: agent:claude-33tl@fg-server
---

# Why

P3 notes of the independent review of plan 261127-1003-h2-step2-core-write-door: (1) the scratch directory of the private graph copy has a predictable name (fgos-search-reader-<pid>-<n>) in the shared temp directory; (2) that copy of graph.db sits in the temp directory; (3) a symlink_metadata check then open leaves a race window; (4) FGOS_DOC_CHECK_MOMENT can be set by hand to pick which checks run.

# Done when

Each of the four is either fixed with its own proof or closed with a written reason; none of them reaches a verdict the door should refuse.

# Notes

Code: packages/semantic-search/rust/src/reader.rs, packages/documentation/rust/src/writer_door/. Better, not bigger (RUL104 (make what exists better, without adding features, layers or mechanisms)): no new feature.
