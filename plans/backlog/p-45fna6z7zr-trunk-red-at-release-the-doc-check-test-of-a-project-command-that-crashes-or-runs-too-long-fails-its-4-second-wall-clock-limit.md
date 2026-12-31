---
id: p-45fna6z7zr
title: "Trunk red at release: the doc check test of a project command that crashes or runs too long fails its 4 second wall-clock limit"
status: proposed
area: documentation
workType: task
created: 2026-12-31
createdBy: supervisor:fgos-bxt6@fg-server2
---

# Why

Release run keeper-release-1798733348583 (fg-server2, commit 526b57ebdf, 2026-12-31) ended checks-failed on one Rust test of 7744: doc_check::a_projects_command_that_crashes_gives_unreadable_answers_or_runs_too_long_follows_its_on_fail. It failed in the full run (4.776 s) and again when rerun alone (5.592 s). A red here stops every requested release until a newer trunk commit.

# Done when

The time the first case spends is measured and its cause named, the test still proves that a project command is cut at its own timeoutSeconds, and it passes in a full release check and in ten runs alone on fg-server2 with no assertion weakened.

# Notes

Both failures are at apps/fgos/tests/doc_check.rs:538, case ["sh", "-c", "exit 3"], message 'the limit holds': one whole `fgos doc check --staged` took 4 s or more. That command exits at once, so the time was not spent in the command's own 1 s limit. Log: .fgos/runtime/head-tickets/keeper/keeper-release-1798733348583.log lines 10254-10270 and 17994-18010. The same test passed in the three release runs before it (4.666 s, 6.443 s and 5.866 s for the whole test); between f8d7bf2548, the last of those, and 526b57ebdf only one plan.md line changed. Machine load is the likely cause and is not proven. Possibly related: p-zpc2cqostm (the doc check time budget is used up before the searches start).
