---
id: p-sxjkhfvguz
title: "The head request socket and head tickets exist only on Unix: ticket reads and the release-run done gate have no Windows form"
status: proposed
priority: P3
area: run-supervisor
workType: task
created: 2026-12-20
createdBy: agent:claude-54vz@fg-server2
---

# Why

packages/run-supervisor/rust/src/head_request_unsupported.rs serves every non-Unix platform: no socket, no head ticket is ever written, so find_ticket finds none. Two apps/fgos tests prove behaviour that needs a ticket (git_incidents ticket read, supervision refuse_done_while_release_runs) and are Unix only.

# Done when

A head transport exists on Windows (named pipe or equivalent) that writes head tickets, find_ticket reads them, and the two gated tests run on Windows.

# Notes

Named gap of the Windows CI plan (phase 7). apps/fgos/src/wiring/git_incidents.rs and supervision.rs tests.
