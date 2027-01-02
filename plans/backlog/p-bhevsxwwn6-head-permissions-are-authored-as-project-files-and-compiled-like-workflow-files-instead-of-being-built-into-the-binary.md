---
id: p-bhevsxwwn6
title: Head permissions are authored as project files and compiled, like workflow files, instead of being built into the binary
status: proposed
area: session-host
workType: task
created: 2026-12-28
createdBy: agent:claude-5ifu@fg-server2
---

# Why

The head permission table is data compiled into the host binary, so changing who may run what needs a code release and a project cannot tune it. Permissions are process the organisation will tune, which the process-outside-code rule puts in configuration.

# Done when

A project changes a head permission without a release; a loosening change is refused without the owner approval; the built-in table is no longer the only source.

# Notes

Today: packages/session-host/contracts/head-permissions.v1.json is included at compile time (permissions.rs), and a domain pack may already add rows from pack.yaml. Prior shape to reuse: fgos workflow compile with --loosened-by (core/skills/fgos-workflow/references/quality-standard.md, Check before you finish). Also covers the write grants of each persona.
