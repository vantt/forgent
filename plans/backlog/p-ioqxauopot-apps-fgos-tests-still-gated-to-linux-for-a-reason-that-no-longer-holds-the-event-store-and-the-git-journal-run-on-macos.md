---
id: p-ioqxauopot
title: "apps/fgos tests still gated to Linux for a reason that no longer holds: the Event Store and the Git journal run on macOS"
status: proposed
priority: P2
area: fgos
workType: task
goal: p-zdcymrx4hm
ceiling: execute
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

About 45 test files and cases in apps/fgos (tests/backlog_door.rs, questions_*.rs, head_*.rs, workflow_verbs.rs, session_write_publish.rs, doctor/event_store.rs, events.rs and others) carry cfg(target_os = linux) with a comment that the Event Store or the Git journal exists on Linux only. Both run on macOS now (platform_supported, git-wal-macos), so the macOS leg never runs those cases and green there proves less than green on Linux.

# Done when

Each of these gates is lifted to Linux and macOS or names a cause that still holds, and the macOS cargo test leg runs them green.

# Notes

Found while making the fgos crate green on macOS; the five init and events cases in tests/cli_tests.rs were lifted there, the rest were left because lifting them is a separate round of macOS runs.
