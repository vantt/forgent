---
id: p-fsod324d4j
title: "Trunk red, flaky: git_recover_confirm_dead reads the exit code file before the shell has written it and fails with ParseIntError Empty"
status: proposed
area: git
workType: task
created: 2026-12-31
createdBy: supervisor:fgos-nbei@fg-server2
---

# Why

Release run keeper-release-1798736161888 (fg-server2, commit 1841341942, 2026-12-31) had git_recover_reaps_leftover_checkouts_and_settles_dead_tickets_leaving_live_untouched fail in the full run and pass on the rerun. The helper recover_as_owner in apps/fgos/tests/git_recover_confirm_dead.rs waits only until the file named by RC exists, then parses it. The shell creates that file before echo writes the code into it, so a poll in between reads an empty text. Such a red costs a release run and hides real failures.

# Done when

recover_as_owner parses the exit code only once it is completely written, every other test helper with the same wait is fixed the same way, and the tests pass with no assertion weakened.

# Notes

Evidence: .fgos/runtime/head-tickets/keeper/keeper-release-1798736161888.log line 10279 on fg-server2: panicked at git_recover_confirm_dead.rs:135:64, ParseIntError { kind: Empty }. Existing safe forms to reuse: apps/fgos/tests/workflow_verbs.rs:274 writes RC.tmp and renames it; human_gate_verb.rs waits while the file is empty. apps/fgos/tests/backlog_checkpoint.rs:134 also waits only for the file to exist. The race is read from the code and matches the error; it was not reproduced on purpose.
