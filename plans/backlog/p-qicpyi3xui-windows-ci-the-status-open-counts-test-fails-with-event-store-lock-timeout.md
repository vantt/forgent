---
id: p-qicpyi3xui
title: "Windows CI: the status open-counts test fails with event-store-lock-timeout"
status: proposed
area: ci
workType: bug
created: 2026-12-24
createdBy: agent:claude-z3j3@fg-server2
---

# Why

On Windows the test "status exposes real open counts" failed with event-store-lock-timeout on commit 5396002b31 (GitHub Actions). A red Windows shard keeps the rc tag workflow from being fully green.

# Done when

The cause is proven and the test passes on Windows CI without weakening what it asserts.

# Notes

Seen during a row audit on 2026-12-24; not reproduced locally.
