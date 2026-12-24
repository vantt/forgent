---
id: p-b3xswz6tjf
title: "Flaky test: test_supervisor_cancellation_path fails under load"
status: proposed
area: host-runtime
workType: bug
created: 2026-12-24
createdBy: agent:claude-z3j3@fg-server2
---

# Why

Seen on 2026-12-24: it fails on unchanged code and can stop a release. Suspected, not proven: its 30 ms cancel fires before the handshake finishes.

# Done when

The cause is proven and 500 loaded runs of the module pass without weakening what the test asserts.

# Notes

Found while delivering the batch of 2026-12-24.
