---
id: p-gjg4notc6p
title: "doc-writer-door: a project check must not replace a built-in check by name"
status: proposed
area: documentation
workType: task
created: 2026-12-28
createdBy: agent:claude-33tl@fg-server
---

# Why

Review finding P2-3 of plan 261127-1003-h2-step2-core-write-door (phase 17 independent review): a project check command registered under a built-in check's name replaces the built-in. That may be intended override behaviour, but nothing in the spec or a test says so, and the checks are read from the main checkout through the protected config path docWriterDoor.

# Done when

The spec states whether a project check may take a built-in name; if not, the reader refuses it with a named code and a test owns it; if yes, a test owns the override and the spec says so.

# Notes

Code: packages/documentation/rust/src/writer_door/checks.rs and packages/config/rust/src/ladder.rs. Found by the code-reviewer of phase 17.
