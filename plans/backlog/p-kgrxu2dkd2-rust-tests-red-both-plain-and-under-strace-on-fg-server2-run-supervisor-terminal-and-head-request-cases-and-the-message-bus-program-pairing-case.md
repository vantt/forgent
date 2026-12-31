---
id: p-kgrxu2dkd2
title: "Rust tests red both plain and under strace on fg-server2: run-supervisor terminal and head_request cases, and the message-bus program pairing case"
status: proposed
area: run-supervisor
workType: bug
created: 2026-12-30
createdBy: agent:claude-h3l2@fg-server2
---

# Why

The tracing measurement of 2026-12-30 (plans/261229-2303-faster-verify-by-better-test-selection/reports/tracing/result.md, on the plan branch) saw them red in both ways: fgos-run-supervisor::test::all (supervise_terminal_fake_herdr blind-time and spinner cases, two head_request cases; the plain runs disagreed) and fgos-message-bus-program a_machine_paired_with_none_opens_no_port_and_a_second_instance_exits. doc_check's time-limit case was red in one plain run of two. Measured outside a sandbox, load up to 26; not yet reproduced alone on main.

# Done when

Each named test is green on a quiet main, or its cause is recorded and fixed without weakening what it proves.

# Notes

Proposed owner: head:supervisor-forgent.
