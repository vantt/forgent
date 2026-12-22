---
id: p-ha5c5pogm6
title: "Windows: the doctor mailbox-hook row reads no record because `mailbox status` answers nothing there"
status: proposed
priority: P2
area: mailbox
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

On a Windows runner with the project opted in to the mailbox, the doctor row mailbox-hook answers `record not checked: no answer` where Linux answers `record: none yet`: mailbox_verbs::status_for_root returns data with neither a record field nor a text. The cause was not measured; the mailbox crates keep cfg(unix) head and record paths (row p-tjeyyvpipj covers the head position only).

# Done when

On Windows `fgos mailbox status` and `fgos mailbox send` read and open the record the way they do on Linux, the doctor row says `record: none yet` for an empty record, and the named gap mailbox-record is deleted from test/cli/helpers/windows-gaps.mjs.

# Notes

Test: test/setup/doctor-registry.test.mjs (the mailbox-hook doctor row case). Code: apps/fgos/src/wiring/doctor/mailbox.rs (record_verdict, hook_row), packages/mailbox/rust/store. Measure first with a Windows scratch run that prints the status envelope.
