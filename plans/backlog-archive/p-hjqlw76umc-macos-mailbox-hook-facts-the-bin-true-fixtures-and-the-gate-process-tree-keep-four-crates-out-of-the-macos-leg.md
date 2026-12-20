---
id: p-hjqlw76umc
title: "macOS: mailbox hook facts, the /bin/true fixtures and the gate process tree keep four crates out of the macOS leg"
status: done
statusC: done
priority: P2
area: process
workType: task
created: 2026-12-19
createdBy: agent:claude-54vz@fg-server2
---

# Why

With the Event Store writing on macOS, event-store-macos run 50533639200 ran each left-out crate whole: fgos-questions, fgos-work-state, fgos-checkout, fgos-observe and fgos-coding were green and left the ci.yml exclusion list; fgos-distribution was green in 50530726624 and red in 50533639200 (a_head_target_is_listed_and_trimmed_to_its_own_budget_unless_a_process_uses_it), so it stays out. Still red, none of it Event Store: fgos-mailbox (63 + 3 tests: the hook facts of the tested CLIs are measured on Linux only, so every CLI is quiet as untested on macOS and the head finder finds no head), fgos app (60 tests: mailbox_routes for the same reason plus `/bin/true`, which macOS lacks, giving agent-cli-missing and NotFound; two pack_release tests), fgos-execution-engine (5 tests: machine private roots, launch pipeline, template discovery, the attempt lock lent to the supervisor, a stub-agent round), fgos-run-supervisor (46 tests: `caller-not-under-head` and a closed reply, the gate process tree is not found).

# Done when

Each of fgos, fgos-mailbox, fgos-execution-engine, fgos-run-supervisor and fgos-distribution has a green whole-crate run in event-store-macos.yml and leaves the exclusion list of ci.yml, or its remaining cause is written in the comment above the list with its owning row.

# Notes

Found by plan 261219-0244-macos-event-store-writes. Commit 551500f6ad of branch macos-es-writes-manual already carries fixtures for part of it (/usr/bin/true in tests, mailbox tests gated to Linux, run-supervisor and apps/fgos test edits); it was not applied because the gates there were not proven per test. Related rows: p-kvujumakn7, p-6vo5qjaaks.
