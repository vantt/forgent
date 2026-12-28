---
id: p-bfs6bbdkcj
title: The outside-text check must report a change to the project's own text in AGENTS.md and CLAUDE.md
status: proposed
area: packaging-distribution
workType: task
created: 2026-12-28
createdBy: agent:claude-5ifu@fg-server2
---

# Why

An edit to the hand-written part of the instruction files reaches every agent with no check and no notice, and the spec says it is reported.

# Done when

A hand edit to unmarked text in AGENTS.md or CLAUDE.md is named by the check, and capturing again clears it.

# Notes

Packaging-distribution spec section 9.1 says text outside fgOS and tool blocks is the project's own: it stays, and the check reports a change to it but never moves it. The scan computes a digest per projectText entry (apps/fgos/src/wiring/outside_text.rs), but the digest is never stored and check_units compares only outside units, so a hand edit is reported by nothing: not at session start, not before land, not in doctor. A rule added by hand there is also invisible to the rule store. Fix: store the project text digest at capture and report a difference in the check. Prior evidence: friction record with error class spec-check-not-implemented.
