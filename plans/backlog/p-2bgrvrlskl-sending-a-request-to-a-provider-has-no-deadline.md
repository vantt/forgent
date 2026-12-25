---
id: p-2bgrvrlskl
title: Sending a request to a provider has no deadline
status: proposed
area: host-runtime
workType: bug
created: 2026-12-24
createdBy: agent:claude-z3j3@fg-server2
---

# Why

Read in code on 2026-12-24, not reproduced: a provider that stays alive and never reads a large request blocks the supervisor, because the request timeout starts only after the write.

# Done when

A send that cannot finish ends with a named failure within the request timeout, proven by a test.

# Notes

Found while delivering the batch of 2026-12-24.
