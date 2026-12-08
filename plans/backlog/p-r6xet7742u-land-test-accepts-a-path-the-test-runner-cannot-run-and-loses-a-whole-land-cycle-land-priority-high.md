---
id: p-r6xet7742u
title: land --test accepts a path the test runner cannot run and loses a whole land cycle (land, priority high)
status: proposed
priority: P1
area: unplaced
created: 2026-12-08
createdBy: secretary:fgos-3ew2@fg-server2
---

# Why

A lead passed a .rs path; the gate fed it to node and failed with ERR_UNKNOWN_FILE_EXTENSION after a full cycle.

# Done when

Land refuses a --test path that the {tests} runner cannot run, by name, before gating.

# Notes

Source: supervisor mailbox report 2026-12-08, relayed by the secretary on the owner's order to open nine throughput rows.
