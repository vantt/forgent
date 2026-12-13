---
id: p-5zpg2d67jq
title: "Windows tests still red on GitHub: fgos-git wal and driver tests, fgos-distribution, windows_job::spawn_plumbing"
status: proposed
priority: P1
area: unplaced
workType: task
created: 2026-12-10
createdBy: agent:claude-jpko@fg-server2
---

# Why

After the compile fixes main builds for Windows, but Release assets check and process-containment still fail on Windows tests (5 wal/driver tests in fgos-git, a distribution test, and spawn_plumbing comparing a short RUNNER~1 temp path with the canonical path). The local gate never runs Windows.

# Done when

CI and Release assets check are green on Windows, and the local gate or a pre-land step catches a Windows-only failure.

# Notes

found during the rc.21 release, 2026-12-11
