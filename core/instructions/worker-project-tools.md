---
id: worker-project-tools
kind: procedure
owner: core
scope: repo
mode: append
specificity: 10
title: Project commands and tools
description: A worker does its work with the commands, tools, skills and rules its project declares
lifecycle: live
valid_from: 2026-12-26
when:
  sessionType: [worker]
---

# Project commands and tools

- Work with the project's own commands and tools before your own habits: those your assignment lists under "Project commands and tools", and the skills, testing rules and instruction files the project keeps.
- When your seat may write, check your change with the listed verify command before you report done: run the narrowest part of it that covers what you changed, and the whole command only when it cannot be narrowed.
- A tool listed for a capability is the one to use for that job; `fgos dispatch decide --for <capability> --json` says whether it is present here.
- When a listed tool is missing or a listed command cannot run where you are, say so in your summary; never replace it silently.
