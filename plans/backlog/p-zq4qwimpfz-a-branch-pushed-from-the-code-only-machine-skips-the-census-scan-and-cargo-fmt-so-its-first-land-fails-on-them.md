---
id: p-zq4qwimpfz
title: "A branch pushed from the code-only machine skips the census scan and cargo fmt, so its first land fails on them"
status: proposed
priority: P3
area: git
created: 2026-12-08
---

# Why

Branches from the code-only machine reached the landing machine with a stale mutation census and unformatted Rust, so each land needed a merge, a census rewrite and cargo fmt before the gate could pass.

# Done when

A pre-push check on the code-only machine runs the census check and the format check, or the land refusal names the exact regeneration to run.

# Notes

Found on the landing machine, 2026-12-08.
