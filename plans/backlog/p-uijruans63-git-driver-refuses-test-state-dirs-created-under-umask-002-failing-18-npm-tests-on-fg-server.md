---
id: p-uijruans63
title: Git driver refuses test state dirs created under umask 002, failing 18 npm tests on fg-server
status: proposed
priority: P3
area: unplaced
workType: task
goal: p-nv73qllhlz
ceiling: execute
created: 2026-12-12
createdBy: agent:claude-v5dw@fg-server2
---

# Why

Seen 2026-10-23 by lane MAIL on every branch and clean-main npm test run on fg-server: 18 failures in test/rust-host/fgctl-upgrade.test.mjs (15), fgctl-init-download-sources (2) and one dispatch test (codex cli-bypass model placeholder). Cause measured by the MAIL V7c lead: the Git driver refuses fresh test state directories created mode 0775 under this machine's umask 002 (and under umask 022 'git-empty-hooks must have mode 0500'). Tests should create their state dirs with explicit modes, or the driver check should be satisfied by the fixture. Owner lane: GIT.

# Done when

Judged at the phase 13 triage of plan 261125-2137 (reports/frozen-work-triage.md).

# Notes

origin: work-store
tsk: tsk-42l7rs4htz
old status: todo
kind: bug
deps: none
refs: none
