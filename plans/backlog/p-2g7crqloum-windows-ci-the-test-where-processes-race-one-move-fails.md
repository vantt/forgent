---
id: p-2g7crqloum
title: "Windows CI: the test where processes race one move fails"
status: proposed
area: ci
workType: bug
created: 2026-12-24
createdBy: agent:claude-z3j3@fg-server2
---

# Why

On Windows the test whose title starts "processes racing one move" failed on commit cf3d757e4c (GitHub Actions). A red Windows shard keeps the rc tag workflow from being fully green.

# Done when

The cause is proven and the test passes on Windows CI without weakening what it asserts.

# Notes

Seen during a row audit on 2026-12-24; not reproduced locally.
