---
id: p-h4ad4zf2a5
title: "Trunk red: render_roundtrip fails because a backlog row carries an intent field that does not survive the render round trip"
status: proposed
area: work-item
workType: bug
created: 2026-12-31
createdBy: agent:claude-h3l2@fg-server2
---

# Why

fgos-work-item render::render_roundtrip::every_backlog_file_parses_renders_and_diffs_empty is red on main under both cargo test and nextest (measured 2026-12-31, branch verify-side-by-side/work, no change of that branch touches it).

# Done when

The test is green on main without weakening what it proves.

# Notes

Proposed owner: head:supervisor-forgent.
