---
id: agent-shell-commands
kind: procedure
owner: core
scope: repo
mode: append
specificity: 10
title: Agent Shell Commands
description: Write shell commands for bash 3.2 and quote every expansion, so one command behaves the same under bash and zsh
lifecycle: live
valid_from: 2026-12-05
related:
  - "[[scratch-artifacts]]"
---

# Agent Shell Commands

Write every shell command for bash 3.2, the floor to write for; fgOS pins Claude Code's shell tool to the host's bash (an
absolute path, usually 5.x). Pass a list as an array or one item per
line, never as one unquoted string; quote every expansion; quote a glob you do not mean the shell to expand. Use no
`mapfile`, associative arrays or `${v,,}`.

A CLI that cannot pin a shell (Codex, agy, and the plain tool path of omp) may run a different interpreter, so do not
assume bash there; quoting keeps a command safe under bash and zsh, and one item per line is the portable form. A trap check covers these CLIs.
Traps, repro commands and per-CLI pin facts:
`plans/261204-1306-agent-shell-pinned-bash/reports/agent-shell-traps.md`.
