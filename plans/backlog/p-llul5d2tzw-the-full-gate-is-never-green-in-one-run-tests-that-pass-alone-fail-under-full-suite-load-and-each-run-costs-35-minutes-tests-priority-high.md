---
id: p-llul5d2tzw
title: "The full gate is never green in one run: tests that pass alone fail under full-suite load, and each run costs 35 minutes (tests, priority high)"
status: proposed
priority: P1
area: unplaced
created: 2026-12-08
createdBy: secretary:fgos-3ew2@fg-server2
planner: head:planner-p-llul5d2tzw
host: fg-server2-jdp2bv
---

# Why

Failing under load but passing alone: npm 1513 (holder-lock 2000ms kill wait), 2497, 3893, cargo an_interrupt_of_the_host_ends_the_bridge_child, mailbox_* ssh-keygen-missing, and a run-tests temp-dir leak ERROR. The supervisor ran the full gate six times in one night.

# Done when

One full gate on an idle machine is green twice in a row, or each flaky test is fixed or bounded with evidence.

# Notes

Source: supervisor mailbox report 2026-12-08, relayed by the secretary on the owner's order to open nine throughput rows.
