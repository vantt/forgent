---
id: p-razdkjyinu
title: Windows path spelling and cmd quoting gaps left in confinement grants and worktree setup
status: proposed
area: runner
workType: bug
created: 2026-12-26
createdBy: agent:claude-z3j3@fg-server2
---

# Why

A linked-worktree grant is accepted only in the verbatim spelling, so a plain path that other code now records is refused as reached through a symlink. The resolver builds other paths with forward slashes too. Worktree setup commands are passed to cmd as an ordinary argument, so commands with quotes break.

# Done when

Plain and verbatim spellings are both accepted, the resolver joins paths natively, and setup commands with quotes run on Windows.

# Notes

Found while fixing two Windows CI tests; not reproduced on a Windows machine.
