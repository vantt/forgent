---
id: p-5pyfijglea
title: Windows has no confinement backend, so the terminal-mode run-supervisor tests skip there
status: proposed
priority: P3
area: run-supervisor
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

The terminal-mode tests start a confined agent through bwrap and a POSIX herdr stand-in; Windows has no confinement backend (a non-goal of the Windows CI plan), so they cannot run on windows-latest. They are skipped by a named gap helper, never silently.

# Done when

A Windows confinement backend exists and the helper entry 'confinement' in test/cli/helpers/windows-gaps.mjs is deleted with every test tagged by it running green on windows-latest.

# Notes

Gap helper: test/cli/helpers/windows-gaps.mjs. Tagged tests: test/run-supervisor/terminal-cutover.test.mjs, terminal-crash-matrix.test.mjs. Source plan: 261220-1626-windows-ci-green phase 6.
